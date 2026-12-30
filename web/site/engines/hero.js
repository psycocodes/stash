// The arrow tunnel and its dimensions. Runs in the hero frame. Recovered from the original bundle, so names are short.
// While the frame is paused it holds requestAnimationFrame, so work wrapped in it waits until the hero is on screen.
import { poseOf } from "./pose.js";
import { WebGLRenderer as eo, CanvasTexture as $i, SRGBColorSpace as Be, Scene as _s, PerspectiveCamera as He, Mesh as tn, PlaneGeometry as xi, ShaderMaterial as en, BufferGeometry as Ye, BufferAttribute as Pe, DoubleSide as sn, WebGLRenderTarget as je, LineSegments as ys, Vector3 as U, LineBasicMaterial as Ji, Matrix4 as ce, Group as Bn, Quaternion as Qe } from "three";
var Uh = window.STASH, Vs = Uh.RM, Je = (i) => document.querySelector(i), sv = Je("#stage"), rv = Je("#tunwrap"), dg = Je("#tun"), av = Je("#log"), ov = Je("#lc"), Fl = "#D42A1E", ro = (i, t = 0, e = 1) => i < t ? t : i > e ? e : i, Le = (i, t, e) => {
  let n = ro((e - i) / (t - i));
  return n * n * (3 - 2 * n);
}, ve = (i, t) => {
  let e = Math.sin(i * 127.1 + t * 311.7) * 43758.5453;
  return e - Math.floor(e);
}, Ol = [[2, 0, 0.6], [2, 1, 1], [2, 2, 1], [0, 3, 0.65], [2, 3, 1], [4, 3, 0.65], [1, 4, 1], [2, 4, 1], [3, 4, 1], [2, 5, 1]], fg = (i) => `<svg viewBox="0 0 20 24">${Ol.map(([t, e, n]) => `<rect x="${t * 4 + 0.3}" y="${e * 4 + 0.3}" width="3.4" height="3.4" fill="${i}" opacity="${n}"/>`).join("")}</svg>`;
Je("#vm") && (Je("#vm").innerHTML = fg(Fl));
var ao = [["youtube.com", "video", "YouTube"], ["x.com", "video", "X"], ["pinterest.com", "photo", "Pinterest"], ["soundcloud.com", "audio", "Music"], ["instagram.com", "photo", "Instagram"], ["reddit.com", "gif", "Reddit"], ["bandcamp.com", "audio", "Music"], ["vimeo.com", "video", "Vimeo"], ["tumblr.com", "photo", "Tumblr"], ["bsky.app", "post", "Bluesky"], ["music.youtube.com", "audio", "YouTube/Podcasts"], ["tiktok.com", "video", "TikTok"]];
(() => {
  let i = Je("#ht");
  if (!i) return;
  let t = i.getContext("2d"), e, n;
  function s(c) {
    let u = i.getBoundingClientRect(), m = Math.min(devicePixelRatio || 1, 2);
    e = u.width, n = u.height, i.width !== Math.round(e * m) && (i.width = e * m, i.height = n * m), t.setTransform(m, 0, 0, m, 0, 0), t.clearRect(0, 0, e, n);
    let h = Math.min(n * 0.7 / 6, e * 0.7 / 5), g = e / 2 - 2.5 * h, _ = n / 2 - 3 * h, y = e < 500 ? 7 : 9;
    for (let f = y / 2; f < n; f += y) for (let p = y / 2 + (f / y | 0) % 2 * y / 2; p < e; p += y) {
      let T = (p - g) / h, C = (f - _) / h, A = 9, w = 1;
      for (let [S, N, R] of Ol) {
        let F = Math.abs(T - (S + 0.5)) - 0.4, G = Math.abs(C - (N + 0.5)) - 0.4, L = F <= 0 && G <= 0 ? Math.max(F, G) : Math.hypot(Math.max(F, 0), Math.max(G, 0));
        L < A && (A = L, w = R);
      }
      let b = A <= 0 ? 0.92 * w : Math.exp(-A * 2.2) * 0.5;
      if (b += 0.06 * Math.sin(p * 0.02 + f * 0.015 + c * 6e-4), b < 0.04) continue;
      let d = y * 0.5 * Math.sqrt(Math.min(1, b));
      t.fillStyle = A <= 0 ? "#f3f1ec" : "rgba(243,241,236,.75)", t.beginPath(), t.arc(p, f, d, 0, 6.283), t.fill();
    }
  }
  let r = false, a = 0, o = 0, l = (c) => {
    if (!r) {
      a = 0;
      return;
    }
    c - o > 80 && (s(c), o = c), a = requestAnimationFrame(l);
  };
  s(0), addEventListener("resize", () => s(performance.now())), Vs || Uh.whenVisible(i, () => {
    r = true, a || (a = requestAnimationFrame(l));
  }, () => {
    r = false;
  });
})();
var oi = () => innerWidth < 760, me = { fov: () => oi() ? 84 : 76, cam: () => oi() ? [0, -0.2, 4.4] : [0, -0.35, 4.2], look: () => oi() ? [0, 0.05, -10] : [0, 0.05, -10], rest: () => oi() ? [0, 1.5, 1.35] : [0, 1.24, 1.05], arc: () => oi() ? [0, 2.6, -7] : [0, 2.8, -8], far: -46, roll: 0.9, bend: [25, 12], lookAhead: -16, logo: () => oi() ? [0, 0.75, 1.4] : [0, 0.62, 1.1], endCam: [0, 0, 6.2], endLook: [0, 0, -10] }, _e = null;
try {
  _e = new eo({ canvas: dg, antialias: true, alpha: true, powerPreference: "high-performance" });
} catch {
}
var pg = Je("#dive"), so = Je(".dive-in"), Wn = document.documentElement, Ai = Je("#ink"), Ht = Ai.getContext("2d");
function mg(i) {
  let [t, e] = ao[i % ao.length], n = 360, s = 210, r = document.createElement("canvas");
  r.width = n, r.height = s;
  let a = r.getContext("2d");
  a.fillStyle = "#fbfaf7", a.fillRect(0, 0, n, s), a.strokeStyle = "#111110", a.lineWidth = 3, a.strokeRect(1.5, 1.5, n - 3, s - 3);
  let o = 9, l = 11, c = 18, u = 18;
  for (let h = 0; h < o; h++) for (let g = 0; g < o; g++) {
    let _ = ve(i * 7 + g, h + i), y = e === "audio" ? h > o - 2 - Math.round(_ * 6) : _ > 0.45;
    a.fillStyle = y ? "#111110" : "#11111022", a.beginPath(), a.arc(c + g * l + l / 2, u + h * l + l / 2, y ? 4 : 2.2, 0, 7), a.fill();
  }
  a.fillStyle = "#7d7b75", a.font = '500 15px "Azeret Mono",monospace', a.fillText(e.toUpperCase(), 134, 40), a.fillStyle = "#111110", a.font = "700 26px Archivo,sans-serif", a.fillText(t, 134, 74), a.fillStyle = "#1111101f", a.fillRect(134, 92, 180, 8), a.fillRect(134, 110, 120, 8), a.fillStyle = Fl, a.fillRect(18, s - 34, 12, 12), a.fillStyle = "#4a4945", a.font = '500 15px "Azeret Mono",monospace', a.fillText("\u2192 Vault", 38, s - 23);
  let m = new $i(r);
  return m.colorSpace = Be, m.anisotropy = 4, m;
}
function gg(i) {
  let [t, e] = ao[i % ao.length], n = 360, s = 210, r = document.createElement("canvas");
  r.width = n, r.height = s;
  let a = r.getContext("2d");
  a.fillStyle = "#141415", a.fillRect(0, 0, n, s), a.strokeStyle = "#EDEBE5", a.lineWidth = 2, a.strokeRect(1, 1, n - 2, s - 2), a.fillStyle = "#EDEBE5", [[0, 0], [n - 7, 0], [0, s - 7], [n - 7, s - 7]].forEach(([h, g]) => a.fillRect(h, g, 7, 7));
  let o = 9, l = 11, c = 18, u = 18;
  for (let h = 0; h < o; h++) for (let g = 0; g < o; g++) {
    let _ = ve(i * 7 + g, h + i), y = e === "audio" ? h > o - 2 - Math.round(_ * 6) : _ > 0.45;
    a.fillStyle = y ? "#EDEBE5" : "#EDEBE526", a.beginPath(), a.arc(c + g * l + l / 2, u + h * l + l / 2, y ? 4 : 2.2, 0, 7), a.fill();
  }
  a.fillStyle = "#8f8d86", a.font = '500 15px "Azeret Mono",monospace', a.fillText(e.toUpperCase(), 134, 40), a.fillStyle = "#EDEBE5", a.font = "700 26px Archivo,sans-serif", a.fillText(t, 134, 74), a.fillStyle = "#EDEBE51f", a.fillRect(134, 92, 180, 8), a.fillRect(134, 110, 120, 8), a.fillStyle = Fl, a.fillRect(18, s - 34, 12, 12), a.fillStyle = "#b9b7b0", a.font = '500 15px "Azeret Mono",monospace', a.fillText("\u2192 Vault", 38, s - 23);
  let m = new $i(r);
  return m.colorSpace = Be, m.anisotropy = 4, m;
}
var Fh = 3;
var zPh = [0, 1, 0.4, 2], zWv = [0.03, 0.047, 0.026, 0.041];
function Ti(i, t, e, n) {
  let d = Math.max(0, Fh - i), f = (p, q, o) => Math.sin(p + q * d) - Math.sin(p) - o * q * d * Math.cos(p);
  n.x = me.bend[0] * e * (f(zPh[0], zWv[0], 1) + 0.2 * f(zPh[1], zWv[1], 1));
  n.y = me.bend[1] * e * (f(zPh[2], zWv[2], 1) + 0.2 * f(zPh[3], zWv[3], 1));
  return n;
}
var Nh = `uniform float uBend,uT,uAX,uAY;uniform vec4 uPh;float bf(float p,float q,float d){return sin(p+q*d)-sin(p)-q*d*cos(p);}
vec2 bend(float z){float d=max(0.0,${Fh.toFixed(1)}-z);return uBend*vec2(uAX*(bf(uPh.x,.03,d)+.2*bf(uPh.y,.047,d)),uAY*(bf(uPh.z,.026,d)+.2*bf(uPh.w,.041,d)));}
uniform float uTw,uR,uWp;uniform vec3 uSh;uniform vec2 uCn,uVw;
vec2 tube(vec2 p,float z){float t=atan(p.y,p.x);vec2 c=abs(vec2(cos(t),sin(t)))/uSh.xy+1e-4;float k=pow(pow(c.x,uSh.z)+pow(c.y,uSh.z),-1.0/uSh.z);float a=t+uTw*max(0.0,-z)*.03;return vec2(cos(a),sin(a))*length(p)*k;}
vec4 lens(vec4 g){if(uWp<.001||g.w<=.05)return g;vec2 q=(g.xy/g.w-uCn)*.5*uVw;float d=(length(q)-uR)/(.22*uR+24.0);q*=1.0+uWp*.42*exp(-d*d);g.xy=(uCn+q/(.5*uVw))*g.w;return g;}`, PF = `uniform float uT,uR,uRim;uniform vec2 uC;uniform vec3 uInkA,uInkB,uHotA,uHotB;
float rimR(vec2 d){float a=atan(d.y,d.x);return uR*(1.0+.045*sin(a*5.0+uT*5.0)+.025*sin(a*11.0-uT*8.0));}
float prt(){if(uR<-.5)return -uR-1.0;vec2 d=gl_FragCoord.xy-uC;return uR<1.0?0.0:1.0-smoothstep(-1.5,1.5,length(d)-rimR(d));}`, zHex = (h) => [1, 3, 5].map((k) => parseInt(h.slice(k, k + 2), 16) / 255), DIM = [
  { n: "", li: 0, g: ["#0B0B0C", "#0B0B0C", "#0B0B0C"], ink: "#EDEBE5", hot: "#D42A1E", l: "#F1EFEA", f: "#0B0B0C", s: "#29292b", sh: [1, 1, 2], sz: [1, 1] },
  { st: 1, n: "YouTube", li: 0, g: ["#8A1026", "#2A0A10", "#0B0B0D"], ink: "#FFFFFF", hot: "#FF0033", l: "#FFFFFF", f: "#8E0D21", s: "#4A0611", sh: [1.95, 1.25, 6], sz: [1.1, 1.05] },
  { st: 2, n: "Instagram", li: 0, g: ["#3A3570", "#110D22", "#07060D"], ink: "#FFFFFF", hot: "#FF5FA2", lab: "#FFFFFF", l: "#8D8378", f: "#D62B70", s: "#8A2A9E", sh: [1.6, 1.6, 2], sz: [0.8, 1.36] },
  { st: 3, n: "X", li: 0, g: ["#9CD3FF", "#0B2233", "#000000"], ink: "#FFFFFF", hot: "#1D9BF0", l: "#FFFFFF", f: "#000000", s: "#2A2E33", f2: "#2C4152", s2: "#070B10", sh: [1.9, 1.4, 8], sz: [1.12, 0.92] },
  { st: 5, n: "Pinterest", li: 1, g: ["#FFFDF8", "#FFF1EE", "#FBDDDD"], ink: "#FFFFFF", hot: "#E60023", l: "#4A1712", f: "#FFFFFF", s: "#F6C9CF", sh: [1.6, 1.5, 2.4], sz: [0.72, 1.7] },
  { n: "Light", li: 1, g: ["#F3F1EC", "#F3F1EC", "#F3F1EC"], ink: "#111110", hot: "#D42A1E", l: "#111110", f: "#F3F1EC", s: "#d3d0c6", sh: [1, 1, 2], sz: [1, 1] },
  { st: 6, n: "Tumblr", li: 0, g: ["#2C6BFF", "#00224A", "#001935"], ink: "#FFFFFF", hot: "#00B8FF", l: "#001935", lab: "#FFFFFF", f: "#FFFFFF", s: "#A9BBD6", tp: "#E3ECFA", sh: [1.5, 1.5, 2], sz: [1, 1] },
  { st: 7, n: "Reddit", li: 0, g: ["#FFF1E8", "#FF6A2B", "#FF4500"], ink: "#FFFFFF", hot: "#FFD0B5", l: "#3A0F00", lab: "#FFFFFF", f: "#FF5A1F", s: "#B83200", tp: "#FF9A6B", sh: [1.8, 1.35, 3], sz: [1, 1] },
  { st: 8, n: "Twitch", li: 0, g: ["#E5D4FF", "#6A2BD9", "#18181B"], ink: "#FFFFFF", hot: "#00F593", l: "#0E0E10", lab: "#FFFFFF", f: "#9146FF", s: "#5A1FB8", tp: "#C9A6FF", sh: [1.7, 1.6, 8], sz: [1, 1] }
];
Object.assign(DIM[7], { st: 1.5, l: "#17110B", sh: [1.76, 1.5, 4.3] });
DIM[13] = { st: 13, n: "TikTok", li: 0, g: ["#25F4EE", "#1A1A1D", "#050506"], ink: "#FFFFFF", hot: "#25F4EE", l: "#050506", lab: "#FFFFFF", f: "#17171A", s: "#FE2C55", tp: "#25F4EE", sh: [1.8, 1.5, 8], sz: [1, 1] };
DIM[14] = { st: 14, n: "SoundCloud", li: 0, g: ["#FFE3CC", "#FF7A1A", "#E84E00"], ink: "#FFFFFF", hot: "#FFE0C2", l: "#3A1200", lab: "#FFFFFF", f: "#FF7700", s: "#C23F00", tp: "#FFB46B", sh: [1.6, 1.6, 2], sz: [1, 1] };
const zNX = { 1: 2, 2: 4, 4: 7, 7: 3, 3: 8, 8: 6, 6: 13, 13: 14 }, zDw = { 1: 6, 2: 6, 4: 3.8, 7: 4.5, 3: 1.55, 8: 0.68, 6: 0.55, 13: 0.4, 14: 0.3 }, zDr = { 7: 0.8, 3: 0.55, 8: 0.36, 6: 0.32, 13: 0.28, 14: 0.25 }, zQk = (k) => k > 5 && k !== 7, zBurstRun = [3, 2, 8, 1, 7, 4], zBurstBack = [4, 7, 1, 8, 2, 3], zBurstT = [0.33, 0.27, 0.22, 0.17, 0.135, 0.105], zLapStep = 1.5;
let zFq = 0, zBq = null, zLap = 0, zBv = 0;
const zIm = {}, zReady = new Promise((ok) => {
  for (const k of ["egg", "dog", "pluto", "cup", "tacos"]) {
    zIm[k] = new Image();
    zIm[k].src = "media/" + k + ".svg";
  }
  Promise.all(Object.values(zIm).map((m) => m.decode().catch(() => {
  }))).then(ok);
}), PICS = { 1: ["yt0", "yt1", "yt2", "yt3", "yt4", "yt5", "yt6", "yt7", "yt8", "yt37", "yt9", "yt10", "yt11", "yt12", "yt13", "yt14", "yt15", "yt16", "yt17", "yt18", "yt19", "yt20", "yt21", "yt22", "yt23", "yt24", "yt25", "yt26", "yt27", "yt28", "yt29", "yt30", "yt31", "yt32", "yt33", "yt34", "yt35", "yt36"], 2: ["egg", "dog", "pluto", "cup", "tacos"], 4: ["pin0", "pin1", "pin2", "pin3", "pin6", "pin4", "pin5", "pin7"] }, CRED = { 2: ["World record egg, Jan 2019", "First photo ever, Jul 2010", "Pluto up close, Jul 2015", "World Cup win, Dec 2022", "Second photo ever: tacos"], 4: ["Pomegranate tart", "Amalfi coast at dusk", "Lemon cake, upgraded", "Custom pet drawings", "Green sea turtle", "Crater lake", "Retro houseplants", "Peonies"] }, POSTS = [["The first post", "21 Mar 2006", ["just setting up", "my twttr"]], ["The Oscars selfie", "3 Mar 2014", ["If only Bradley's", "arm was longer."]], ["The first hashtag", "23 Aug 2007", ["how do you feel about using", "# (pound) for groups."]], ["Nuggs for Carter", "6 Apr 2017", ["A MAN NEEDS", "HIS NUGGS"]], ["Ice on Mars", "20 Jun 2008", ["We have ICE!!!!!"]], ["Miracle on the Hudson", "15 Jan 2009", ["There's a plane", "in the Hudson."]]], HEAD = [["history of the entire world, i guess", "bill wurtz"], ["$456,000 Squid Game In Real Life!", "MrBeast"], ["hi, I'm Dream.", "Dream"], ["lofi hip hop radio", "Lofi Girl"], ["Going Tip to Tip with Michael Reeves", "Ludwig"], ["Never Gonna Give You Up", "Rick Astley"], ["Numa Numa", "Gary Brolsma"], ["Me at the zoo", "jawed"], ["The Power of Suggestion", "Vsauce"], ["Fireplace Ambience \u2013 Cozy Fire for Relaxation & Background Viewing", "A YouTube classic"], ["Why do YouTube views freeze at 301?", "Numberphile"], ["The Roomba That Screams", "Michael Reeves"], ["STFU", "Pink Guy"], ["b**** lasagna", "PewDiePie"], ["32 Kill Solo Squads", "Ninja"], ["Garlic Bread to the Edge of Space", "Tom Scott"], ["An IQ Too High?", "Real Science"], ["Despacito", "Luis Fonsi"], ["Searching For A World That Doesn't Exist", "Wifies"], ["This Video Has X Views", "Tom Scott"], ["I Crossed Japan Without a Map", "Ludwig"], ["Gangnam Style", "PSY"], ["Keyboard Cat", "A YouTube classic"], ["Teaching a Robot Dog to Pee Beer", "Michael Reeves"], ["Nyan Cat", "A YouTube classic"], ["lofi hip hop radio, live now", "Lofi Girl"], ["Evolution of Dance", "Judson Laipply"], ["Glitter Bomb 1.0", "Mark Rober"], ["What Does The Fox Say?", "Ylvis"], ["The Banach-Tarski Paradox", "Vsauce"], ["Chocolate Rain", "Tay Zonday"], ["Humans Need Not Apply", "CGP Grey"], ["Double Rainbow", "A YouTube classic"], ["All Star", "Smash Mouth"], ["Get Stick Bugged", "A YouTube classic"], ["Sandstorm", "Darude"], ["HEYYEYAAEYAAAEYAEYAA", "A YouTube classic"], ["Surprised Kitty", "A YouTube classic"]], zN = (k) => k === 1 ? HEAD.length : k === 2 ? 5 : k === 4 ? 8 : 6;
const STK = { 9: ["c_sub", "y_bell", "y_clap", "y_live", "y_thumb", "y_phones", "y_chat", "y_film", "y_popcorn"], 10: ["p_flower"], 11: ["n_star2", "n_bolt", "n_orange", "n_spiral", "n_skull", "n_green", "n_tri", "n_yellow", "n_bolt"] };
function zFeed() {
  const w = 320, h = 427, c = document.createElement("canvas");
  c.width = w * 4;
  c.height = h * 3;
  const x = c.getContext("2d"), m = new $i(c);
  m.colorSpace = "";
  m.anisotropy = 8;
  const T = (s, a, b, z, f, wt = 600, al = "left", mw) => {
    x.fillStyle = f;
    x.textAlign = al;
    x.font = wt + " " + z + "px Archivo,sans-serif";
    x.fillText(s, a, b, mw);
  }, G = (...k) => {
    const g = x.createLinearGradient(0, 52, w, h - 90);
    k.forEach((q, n) => g.addColorStop(n / (k.length - 1), q));
    return g;
  }, big = (L, z, f) => L.forEach((q, n) => T(q, w / 2, 52 + 142 + (n - (L.length - 1) / 2) * z * 1.02 + z * 0.34, z, f, 900, "center", w - 36)), im = (k) => () => {
    const g = zIm[k];
    if (g && g.naturalWidth) {
      const q = Math.max(w / g.naturalWidth, 284 / g.naturalHeight), a = w / q, b = 284 / q;
      x.drawImage(g, (g.naturalWidth - a) / 2, (g.naturalHeight - b) / 2, a, b, 0, 52, w, 284);
    }
  }, bg = (...k) => {
    x.fillStyle = G(...k);
    x.fillRect(0, 52, w, 284);
  };
  const P = [
    ["just.an.egg", "still the egg", im("egg")],
    ["one.more", "ok this is the last one", () => {
      bg("#5B2BD6", "#FF3D7F", "#FFB347");
      big(["ONE", "MORE", "POST"], 78, "#fff");
    }],
    ["very.good.dog", "he has seen things", im("dog")],
    ["the.feed", "there is no bottom", () => {
      bg("#0C0714", "#2B0F4A");
      x.strokeStyle = "#FF3D7F";
      x.lineWidth = 11;
      x.lineCap = "round";
      x.beginPath();
      for (let q = 0; q <= 150; q++) {
        const a = q * 0.17, z = 4 + q * 0.82;
        x[q ? "lineTo" : "moveTo"](w / 2 + Math.cos(a) * z, 194 + Math.sin(a) * z);
      }
      x.stroke();
    }],
    ["night.owl", "why are you awake", () => {
      bg("#070B24", "#1B1450", "#3B1D6E");
      for (let q = 0; q < 40; q++) {
        x.fillStyle = "#fff";
        x.globalAlpha = 0.3 + 0.6 * ve(q, 3);
        x.fillRect(ve(q, 1) * w, 52 + ve(q, 2) * 284, 2.4, 2.4);
      }
      x.globalAlpha = 1;
      big(["3:47", "AM"], 98, "#FFF3C4");
    }],
    ["far.away.rock", "a planet, sort of", im("pluto")],
    ["suggested", "because you blinked", () => {
      bg("#FF7A3D", "#FF3D7F");
      big(["SUGGESTED", "FOR YOU"], 54, "#fff");
      T("you paused for 0.4 seconds", w / 2, 300, 17, "#fff", 600, "center");
    }],
    ["the.trophy", "they won. again.", im("cup")],
    ["all.done", "just kidding", () => {
      bg("#101014", "#1E1B2E");
      x.strokeStyle = "#FF3D7F";
      x.lineWidth = 9;
      x.beginPath();
      x.arc(w / 2, 146, 42, 0, 7);
      x.stroke();
      x.beginPath();
      x.moveTo(w / 2 - 19, 147);
      x.lineTo(w / 2 - 5, 162);
      x.lineTo(w / 2 + 21, 131);
      x.stroke();
      T("You're all caught up", w / 2, 238, 27, "#fff", 800, "center");
      T("here are 4,000 more", w / 2, 270, 20, "#A9A4B8", 600, "center");
    }],
    ["taco.tuesday", "it is thursday", im("tacos")],
    ["day.1.of.90", "a stranger's holiday", () => {
      bg("#35C5EE", "#FFE3A8", "#F2B56B");
      x.fillStyle = "#FFF6D0";
      x.beginPath();
      x.arc(236, 122, 34, 0, 7);
      x.fill();
      x.fillStyle = "#1C8FB8";
      x.fillRect(0, 214, w, 44);
      x.fillStyle = "#F2C98A";
      x.fillRect(0, 256, w, 80);
      x.strokeStyle = "#6B3F1D";
      x.lineWidth = 11;
      x.beginPath();
      x.moveTo(80, 300);
      x.quadraticCurveTo(74, 200, 104, 140);
      x.stroke();
      x.fillStyle = "#167A4A";
      for (let q = 0; q < 6; q++) {
        x.save();
        x.translate(104, 140);
        x.rotate(q * 1.05);
        x.beginPath();
        x.ellipse(34, 0, 38, 10, 0.2, 0, 7);
        x.fill();
        x.restore();
      }
    }],
    ["sleep.is.free", "ad, ironically", () => {
      bg("#B9A7FF", "#7B5BE8");
      x.fillStyle = "#fff";
      x.beginPath();
      x.roundRect(58, 150, 204, 96, 44);
      x.fill();
      x.fillStyle = "#E9E2FF";
      x.beginPath();
      x.roundRect(78, 166, 164, 62, 30);
      x.fill();
      big(["GO TO BED"], 40, "#2B0F5A");
    }]
  ];
  const go = () => {
    P.forEach(([n, k, f], q) => {
      x.save();
      x.translate(q % 4 * w, Math.floor(q / 4) * h);
      x.beginPath();
      x.rect(0, 0, w, h);
      x.clip();
      x.fillStyle = "#0E0D13";
      x.fillRect(0, 0, w, h);
      const rg = x.createLinearGradient(12, 40, 44, 10);
      rg.addColorStop(0, "#FFB347");
      rg.addColorStop(0.5, "#FF3D7F");
      rg.addColorStop(1, "#5B2BD6");
      x.strokeStyle = rg;
      x.lineWidth = 3.5;
      x.beginPath();
      x.arc(29, 26, 15, 0, 7);
      x.stroke();
      x.fillStyle = ["#FFD27A", "#8AD8FF", "#C9A6FF", "#7CE0A8"][q % 4];
      x.beginPath();
      x.arc(29, 26, 10.5, 0, 7);
      x.fill();
      T(n, 54, 24, 16, "#fff", 700);
      T(q * 7 % 23 + 1 + "h", 54, 41, 12, "#8C8799", 500);
      for (let a = 0; a < 3; a++) {
        x.fillStyle = "#fff";
        x.beginPath();
        x.arc(w - 32 + a * 8, 26, 2.1, 0, 7);
        x.fill();
      }
      try {
        f();
      } catch {
      }
      x.lineWidth = 3.4;
      x.lineJoin = "round";
      x.strokeStyle = "#fff";
      const lk = q % 2 === 0;
      x.beginPath();
      x.moveTo(27, 373);
      x.bezierCurveTo(6, 360, 12, 342, 27, 354);
      x.bezierCurveTo(42, 342, 48, 360, 27, 373);
      if (lk) {
        x.fillStyle = "#FF2E55";
        x.fill();
      } else x.stroke();
      x.beginPath();
      x.arc(68, 359, 10.5, 0.9, 6.9);
      x.lineTo(78, 371);
      x.closePath();
      x.stroke();
      x.beginPath();
      x.moveTo(98, 349);
      x.lineTo(120, 349);
      x.lineTo(108, 370);
      x.lineTo(105, 357);
      x.closePath();
      x.stroke();
      T(k, 18, 404, 17, "#E9E6F2", 600, "left", w - 36);
      x.restore();
    });
    m.needsUpdate = true;
  };
  go();
  zReady.then(() => setTimeout(go, 250));
  return m;
}
const zTalk = "just setting up my account|saving this for later|this thread is so good|1/37|a thread on why your files keep vanishing|tab 47 of 212|does anyone have the original link|the link is dead|ok but why is this so good|unpopular opinion: folders are great|who else is awake|this post was deleted|i will read this later|(i did not)|bookmarks: 4,812|read: 3|someone please archive this|it was right here a second ago|where did i save that video|drafts are just posts that got scared|hot take: sleep is good|this is the best thing i have seen all week|replying to myself so i can find this again|you saved this in 2021|does this work offline|one more scroll and then bed|the timeline is unwell today|i had a whole folder of these|wait it is gone|source?|adding this to the pile|my camera roll is 90% screenshots|has anyone actually read their bookmarks|refresh|refresh|refresh|this aged well|this did not age well|posting so i do not forget|good morning to everyone except my phone storage|quote this with your best one|you have reached the end (you have not)|saved to a folder i will never open|can someone send me the file|not the link, the file|it said link in bio and there was no link|i know i saw it somewhere|this used to be a video|still thinking about this one|the replies are better than the post|pinned|edited|2h|just now|3 years ago".split("|");
function zWords() {
  const DP = oi() ? 0.75 : 1, W = 4096 * DP, Hh = 1024 * DP, c = document.createElement("canvas");
  c.width = W;
  c.height = Hh;
  const m = new $i(c);
  m.colorSpace = "";
  m.anisotropy = 16;
  m.wrapS = 1e3;
  const go = () => {
    const x = c.getContext("2d");
    x.setTransform(DP, 0, 0, DP, 0, 0);
    x.fillStyle = "#000";
    x.fillRect(0, 0, 4096, 1024);
    x.textBaseline = "middle";
    x.fillStyle = "#fff";
    for (let q = 0; q < 32; q++) {
      x.font = (q % 5 === 2 ? "800" : "560") + " 24px Archivo,sans-serif";
      let y = q * 32 + 17, X = 0, k = Math.floor(ve(q, 3) * zTalk.length);
      const st0 = [1, 7, 11, 13, 17, 19, 23][q % 7], L = [];
      while (X < 4200) {
        const t = zTalk[k % zTalk.length];
        k += st0;
        const w = x.measureText(t).width;
        L.push([t, w]);
        X += w + 34;
      }
      L.pop();
      const tot = L.reduce((a, b) => a + b[1], 0), gp = (4096 - tot) / L.length;
      X = 0;
      for (const [t, w] of L) {
        x.fillText(t, X, y);
        X += w + gp;
      }
    }
    m.needsUpdate = true;
    try {
      _e.initTexture(m);
    } catch {
    }
  };
  go();
  try {
    Promise.all([document.fonts.load("560 24px Archivo"), document.fonts.load("800 24px Archivo")]).then(go);
  } catch {
  }
  return m;
}
const zMin = [];
function zMini(g) {
  const a = g.naturalWidth / 8, b = g.naturalHeight / 6;
  [1, 46, 14, 9, 0, 25, 38, 5, 27, 43].forEach((n, k) => {
    const c = zMin[k] || document.createElement("canvas");
    c.width = c.height = 160;
    const e = Math.min(a, b) * 0.94;
    c.getContext("2d").drawImage(g, n % 8 * a + (a - e) / 2, Math.floor(n / 8) * b + (b - e) / 2, e, e, 0, 0, 160, 160);
    zMin[k] = c;
  });
}
function zAtlas() {
  const c = document.createElement("canvas");
  c.width = 16;
  c.height = 12;
  const x = c.getContext("2d"), m = new $i(c);
  x.fillStyle = "#F1DAD4";
  x.fillRect(0, 0, 16, 12);
  m.colorSpace = "";
  m.anisotropy = 8;
  let best = 0;
  const put = (src, q, no) => {
    const g = new Image();
    g.onload = () => {
      if (q <= best || !g.naturalWidth) return;
      const w = document.createElement("canvas"), z = q > 1 && oi() ? 0.75 : 1;
      w.width = Math.round(g.naturalWidth * z);
      w.height = Math.round(g.naturalHeight * z);
      w.getContext("2d").drawImage(g, 0, 0, w.width, w.height);
      best = q;
      zMini(g);
      m.dispose();
      m.image = w;
      m.needsUpdate = true;
      window.__pins = q;
      try {
        _e.initTexture(m);
      } catch {
      }
    };
    g.onerror = () => no && no();
    g.src = src;
  }, get = (n) => put("media/pins.webp", 2, () => n < 3 && setTimeout(() => get(n + 1), 2500 * (n + 1)));
  put("media/pins-low.webp", 1);
  setTimeout(() => requestAnimationFrame(() => get(0)), 3500);
  return m;
}
function zInk(x, k) {
  const N = "#0B0716", Y = "#FFE800", M = "#FF2BC8", C = "#19EDF2", R = "#FF1F3D", W = "#fff";
  x.lineJoin = "round";
  x.lineCap = "round";
  const star = (cx, cy, n, a, b, rot = 0, wob = 0) => {
    x.beginPath();
    for (let q = 0; q < n * 2; q++) {
      const t = rot + q * Math.PI / n, z = (q % 2 ? b : a) * (1 + wob * (ve(q, n) - 0.5));
      q ? x.lineTo(cx + Math.sin(t) * z, cy - Math.cos(t) * z) : x.moveTo(cx + Math.sin(t) * z, cy - Math.cos(t) * z);
    }
    x.closePath();
  }, ink = (f, w = 12) => {
    x.lineWidth = w * 2;
    x.strokeStyle = N;
    x.stroke();
    x.fillStyle = f;
    x.fill();
  }, dots = (c, up) => {
    x.save();
    x.clip();
    x.fillStyle = c;
    for (let j = 0; j < 26; j++) for (let q = 0; q < 26; q++) {
      const v = j / 25, z = 8.4 * Math.max(0, up ? 1 - v * 1.7 : v * 1.7 - 0.7);
      if (z > 0.6) {
        x.beginPath();
        x.arc(q * 15 + j % 2 * 7.5, j * 15, z, 0, 7);
        x.fill();
      }
    }
    x.restore();
  }, word = (s, z, f, rot = -0.12, cy = 192) => {
    x.save();
    x.translate(192, cy);
    x.rotate(rot);
    x.transform(1, 0, -0.12, 1, 0, 0);
    x.font = "italic 900 " + z + "px Archivo,Impact,sans-serif";
    x.textAlign = "center";
    x.textBaseline = "middle";
    const w = x.measureText(s).width;
    if (w > 300) x.scale(300 / w, 1);
    x.lineWidth = 30;
    x.strokeStyle = N;
    x.strokeText(s, 9, 11);
    x.strokeText(s, 0, 0);
    x.lineWidth = 11;
    x.strokeStyle = W;
    x.strokeText(s, 0, 0);
    x.fillStyle = f;
    x.fillText(s, 0, 0);
    x.restore();
  }, boom = (s, z, back, front, txt, dot, n) => {
    star(200, 204, n, 176, 112, 0.1, 0.3);
    ink(N, 6);
    star(190, 190, n, 176, 112, 0.1, 0.3);
    ink(back);
    star(190, 190, n, 140, 88, 0.1, 0.3);
    x.fillStyle = front;
    x.fill();
    dots(dot);
    word(s, z, txt);
  };
  const flat = (f) => {
    x.fillStyle = f;
    x.fill();
  }, s7 = (a, b, z, rot) => {
    x.beginPath();
    for (let q = 0; q < 14; q++) {
      const t = rot + q * Math.PI / 7, m = z * (q % 2 ? 0.36 : 0.78 + 0.24 * ve(q, 5));
      q ? x.lineTo(a + Math.sin(t) * m, b - Math.cos(t) * m) : x.moveTo(a + Math.sin(t) * m, b - Math.cos(t) * m);
    }
    x.closePath();
  };
  if (k.startsWith("c_n")) {
    const pill = (ic, a, b, f) => {
      x.fillStyle = "#0007";
      x.beginPath();
      x.roundRect(12, 140, 364, 122, 34);
      x.fill();
      x.fillStyle = "#1C1926";
      x.beginPath();
      x.roundRect(8, 130, 368, 122, 34);
      x.fill();
      x.strokeStyle = "#ffffff30";
      x.lineWidth = 3;
      x.stroke();
      const g = x.createLinearGradient(28, 230, 104, 152);
      g.addColorStop(0, "#FFB347");
      g.addColorStop(0.5, "#FF3D7F");
      g.addColorStop(1, "#5B2BD6");
      x.fillStyle = f || g;
      x.beginPath();
      x.roundRect(28, 153, 76, 76, 22);
      x.fill();
      ic();
      x.fillStyle = "#fff";
      x.textAlign = "left";
      x.textBaseline = "alphabetic";
      x.font = "800 34px Archivo,sans-serif";
      x.fillText(a, 122, 186, 238);
      x.fillStyle = "#B8B2C8";
      x.font = "600 25px Archivo,sans-serif";
      x.fillText(b, 122, 220, 238);
    }, ht = (a, b, z, f) => {
      x.fillStyle = f;
      x.beginPath();
      x.moveTo(a, b + z * 0.9);
      x.bezierCurveTo(a - z * 1.5, b - z * 0.1, a - z * 0.8, b - z * 1.15, a, b - z * 0.35);
      x.bezierCurveTo(a + z * 0.8, b - z * 1.15, a + z * 1.5, b - z * 0.1, a, b + z * 0.9);
      x.fill();
    }, tx = (q, z) => () => {
      x.fillStyle = "#fff";
      x.textAlign = "center";
      x.textBaseline = "middle";
      x.font = "900 " + z + "px Archivo,sans-serif";
      x.fillText(q, 66, 193);
    };
    if (k === "c_nLike") pill(() => ht(66, 192, 23, "#fff"), "99+ likes", "none of them matter");
    else if (k === "c_nOne") pill(tx("+1", 36), "one more", "just the one");
    else if (k === "c_nTime") pill(tx("zZ", 36), "3:47 AM", "still scrolling", "#3B2A8C");
    else if (k === "c_nBat") pill(tx("2%", 32), "low battery", "plug in, keep going", "#E0243C");
    else if (k === "c_nReel") pill(tx("\u25B6", 32), "up next", "4,000 more");
    else if (k === "c_nBed") pill(tx("!", 48), "bedtime", "ignored 6 times", "#2B6BFF");
    else if (k === "c_nHeart") {
      ht(200, 204, 126, "#5B2BD6");
      ht(190, 190, 126, "#FF2E63");
      x.fillStyle = "#fff9";
      x.beginPath();
      x.ellipse(126, 142, 26, 15, -0.7, 0, 7);
      x.fill();
    } else {
      for (let q = 0; q < 3; q++) {
        x.strokeStyle = "rgba(255,255,255," + (0.25 + 0.3 * q) + ")";
        x.lineWidth = 16;
        x.lineCap = x.lineJoin = "round";
        x.beginPath();
        x.moveTo(132, 150 - q * 46);
        x.lineTo(192, 96 - q * 40);
        x.lineTo(252, 150 - q * 46);
        x.stroke();
      }
      x.fillStyle = "#fff";
      x.beginPath();
      x.roundRect(140, 172, 104, 210, 52);
      x.fill();
      x.fillStyle = "#FFB38A";
      x.beginPath();
      x.roundRect(150, 182, 84, 200, 42);
      x.fill();
      x.fillStyle = "#FFE2D2";
      x.beginPath();
      x.roundRect(166, 192, 52, 60, 24);
      x.fill();
    }
    return;
  }
  if (k === "c_sub") {
    x.fillStyle = "#0F0F0F";
    x.beginPath();
    x.roundRect(8, 132, 368, 128, 64);
    x.fill();
    x.fillStyle = "#FF0033";
    x.beginPath();
    x.roundRect(16, 138, 352, 112, 56);
    x.fill();
    x.fillStyle = "#fff";
    x.font = "800 56px Archivo,sans-serif";
    x.textAlign = "center";
    x.textBaseline = "middle";
    x.fillText("Subscribe", 192, 197, 300);
    return;
  }
  if (k === "c_st7" || k === "c_st7b") {
    const m = k === "c_st7";
    s7(206, 200, 180, 0.2);
    flat("#FF35D6");
    s7(190, 190, 180, 0.2);
    flat(m ? "#6C63F0" : "#4BFF9E");
    return;
  }
  if (k === "c_tape" || k === "c_tape2") {
    const m = k === "c_tape", T = (a, b, w, h, f) => {
      x.fillStyle = f;
      x.beginPath();
      x.moveTo(a + 34, b);
      x.lineTo(a + w + 34, b);
      x.lineTo(a + w, b + h);
      x.lineTo(a, b + h);
      x.closePath();
      x.fill();
    };
    T(70, 120, 210, 74, m ? "#F1FF6Bee" : "#00E0B0ee");
    T(40, 172, 210, 70, "#FFF6FFf2");
    T(66, 152, 180, 42, m ? "#FFF200cc" : "#B6FF2Ecc");
    x.fillStyle = m ? "#00D0A0" : "#FF3D96";
    x.fillRect(262, 176, 22, 14);
    x.fillRect(290, 166, 12, 12);
    return;
  }
  if (k === "c_dash") {
    for (let q = 0; q < 10; q++) {
      x.save();
      x.translate(192, 192);
      x.rotate(q * Math.PI / 5 + 0.1);
      x.scale(1, 0.9);
      x.fillStyle = q % 3 === 0 ? "#3B8BFF" : q % 2 ? "#FFF200" : "#B6FF2E";
      x.beginPath();
      x.moveTo(-15, -84);
      x.lineTo(15, -84);
      x.lineTo(34, -164);
      x.lineTo(-34, -164);
      x.closePath();
      x.fill();
      x.restore();
    }
    return;
  }
  if (k === "c_ast") {
    x.strokeStyle = "#FFF200";
    x.lineWidth = 34;
    for (let q = 0; q < 3; q++) {
      const a = q * 1.05 + 0.25;
      x.beginPath();
      x.moveTo(192 - Math.cos(a) * 130, 192 - Math.sin(a) * 130);
      x.quadraticCurveTo(200, 176, 192 + Math.cos(a) * (110 + q * 16), 192 + Math.sin(a) * (130 - q * 12));
      x.stroke();
    }
    return;
  }
  if (k === "c_love") {
    const hp = (a, b, z) => {
      x.beginPath();
      x.moveTo(a, b + z * 0.95);
      x.lineTo(a - z * 1.12, b - z * 0.12);
      x.lineTo(a - z * 0.82, b - z * 0.82);
      x.lineTo(a - z * 0.3, b - z * 0.74);
      x.lineTo(a, b - z * 0.34);
      x.lineTo(a + z * 0.36, b - z * 0.9);
      x.lineTo(a + z * 0.94, b - z * 0.66);
      x.lineTo(a + z * 1.1, b - z * 0.02);
      x.closePath();
    };
    hp(212, 206, 150);
    flat("#5A2BFF");
    hp(190, 190, 150);
    flat("#FF3D96");
    dots("#FFF200", 1);
    return;
  }
  if (k === "c_zig") {
    const P = [[250, 10], [96, 206], [186, 196], [110, 374], [300, 150], [208, 164], [300, 34]], d = (a, b) => {
      x.beginPath();
      P.forEach((p, q) => q ? x.lineTo(p[0] + a, p[1] + b) : x.moveTo(p[0] + a, p[1] + b));
      x.closePath();
    };
    d(16, 10);
    flat("#FF35D6");
    d(0, 0);
    flat("#FFF200");
    return;
  }
  if (k === "c_lens") {
    s7(192, 192, 186, 0.5);
    flat("#FFF200");
    s7(192, 192, 160, 0.5);
    flat("#FF9A7A");
    s7(192, 192, 140, 0.5);
    flat("#1B0616");
    x.strokeStyle = "#FFF200";
    x.lineWidth = 15;
    x.beginPath();
    x.arc(192, 192, 42, 0, 7);
    x.stroke();
    x.fillStyle = "#FF3D96";
    x.beginPath();
    x.arc(192, 192, 15, 0, 7);
    x.fill();
    return;
  }
  if (k === "c_pow") boom("POW!", 118, R, Y, R, "#FF9A1F", 13);
  else if (k === "c_wow") boom("WOW!", 112, Y, M, C, "#A50FD0", 11);
  else if (k === "c_bam") boom("BAM!", 116, W, C, Y, "#2B6BFF", 14);
  else if (k === "c_zap") boom("ZAP!", 120, M, "#4A1BE8", Y, C, 12);
  else if (k === "c_heart") {
    const hp = (a, b, z) => {
      x.beginPath();
      x.moveTo(a, b + z * 0.95);
      x.bezierCurveTo(a - z * 1.55, b - z * 0.1, a - z * 0.85, b - z * 1.2, a, b - z * 0.38);
      x.bezierCurveTo(a + z * 0.85, b - z * 1.2, a + z * 1.55, b - z * 0.1, a, b + z * 0.95);
      x.closePath();
    };
    hp(206, 208, 150);
    ink(N, 8);
    hp(190, 192, 150);
    ink(R);
    dots("#A80A28");
    x.beginPath();
    x.ellipse(118, 132, 30, 18, -0.7, 0, 7);
    x.fillStyle = W;
    x.fill();
  } else if (k === "c_star") {
    star(204, 212, 5, 164, 74);
    ink(N, 8);
    star(188, 196, 5, 164, 74);
    ink(Y);
    dots("#FF9A1F");
    star(188, 196, 5, 70, 31);
    x.fillStyle = W;
    x.fill();
  } else if (k === "c_bolt") {
    const P = [[232, 18], [84, 214], [176, 204], [120, 366], [306, 150], [206, 160], [286, 40]], d = (a, b) => {
      x.beginPath();
      P.forEach((p, q) => q ? x.lineTo(p[0] + a, p[1] + b) : x.moveTo(p[0] + a, p[1] + b));
      x.closePath();
    };
    d(14, 12);
    ink(M, 10);
    d(0, 0);
    ink(Y);
    dots("#FF9A1F");
  } else if (k === "c_zoom") {
    for (let q = 0; q < 5; q++) {
      const h = 112 + q * 40;
      x.beginPath();
      x.moveTo(20 + ve(q, 5) * 50, h);
      x.lineTo(330, h - 13);
      x.lineTo(330, h + 13);
      x.closePath();
      ink([C, Y, M, C, Y][q], 7);
    }
    word("ZOOM!", 128, W, -0.06);
  } else if (k === "c_bubble") {
    x.beginPath();
    x.moveTo(110, 250);
    x.lineTo(70, 350);
    x.lineTo(190, 268);
    x.closePath();
    ink(W);
    x.beginPath();
    x.ellipse(192, 170, 164, 112, 0, 0, 7);
    ink(W);
    x.beginPath();
    x.moveTo(116, 244);
    x.lineTo(88, 326);
    x.lineTo(184, 262);
    x.closePath();
    x.fillStyle = W;
    x.fill();
    x.save();
    x.beginPath();
    x.ellipse(192, 170, 158, 106, 0, 0, 7);
    dots("#FFB9EC");
    x.restore();
    word("LIKED!", 96, R, -0.05, 170);
  } else {
    const P = [[120, 220, 74], [196, 160, 92], [274, 212, 72], [214, 256, 70], [140, 268, 54], [262, 268, 50]], b = (q, a) => {
      for (const [u, v, z] of P) {
        x.beginPath();
        x.arc(u + a, v + a, z + q, 0, 7);
        x.fill();
      }
    };
    x.fillStyle = N;
    b(13, 8);
    b(13, 0);
    x.fillStyle = W;
    b(0, 0);
    x.save();
    x.beginPath();
    for (const [u, v, z] of P) {
      x.moveTo(u + z, v);
      x.arc(u, v, z, 0, 7);
    }
    dots(C);
    x.restore();
    x.strokeStyle = N;
    x.lineWidth = 10;
    for (const [u, v, z, a] of [[190, 176, 56, 3.6], [270, 220, 40, 4.4], [128, 232, 42, 3.2]]) {
      x.beginPath();
      x.arc(u, v, z, a, a + 1.5);
      x.stroke();
    }
  }
}
function zStick(k) {
  const c = document.createElement("canvas");
  c.width = c.height = 384;
  const x = c.getContext("2d"), m = new $i(c);
  m.anisotropy = 4;
  zReady.then(() => document.fonts?.load?.("italic 900 80px Archivo")).catch(() => {
  }).then(() => {
    if (k[1] === "_" && k[0] === "c") {
      zInk(x, k);
      m.needsUpdate = true;
      return;
    }
    const g = zIm[k];
    if (g && g.naturalWidth) {
      x.drawImage(g, 0, 0, 384, 384);
      m.needsUpdate = true;
    }
  });
  return m;
}
const zYw = {};
{
  const show = (k) => {
    const f = zYw[k];
    f && f.forEach((q) => q());
  }, put = (k, src, q) => {
    const g = new Image();
    g.onload = () => {
      if (!g.naturalWidth || zIm[k] && zIm[k].q > q) return;
      g.q = q;
      zIm[k] = g;
      show(k);
    };
    g.src = src;
  };
  put("yt37", "media/yt37.webp", 2);
  const go = () => {
    for (const k of ["yt0", "yt1", "yt2", "yt3", "yt4", "yt5", "yt6", "yt7", "yt8", "yt9", "yt10", "yt11", "yt12", "yt13", "yt14", "yt15", "yt16", "yt17", "yt18", "yt19", "yt20", "yt21", "yt22", "yt23", "yt24", "yt25", "yt26", "yt27", "yt28", "yt29", "yt30", "yt31", "yt32", "yt33", "yt34", "yt35", "yt36"]) put(k, "media/" + k + ".webp", 2);
  };
  go();
}
function zTile(dim, i) {
  const W = dim === 2 ? 216 : dim === 4 ? 230 : 380, Hh = dim === 2 ? 424 : dim === 4 ? 340 : dim === 3 ? 180 : 286, c = document.createElement("canvas"), DP = dim === 1 ? 1.5 : 2;
  c.width = W * DP;
  c.height = Hh * DP;
  const x = c.getContext("2d");
  x.scale(DP, DP);
  const v = (k) => ve(i * 13 + k, dim * 7), rr = (a, b, w, h, q, f) => {
    x.fillStyle = f;
    x.beginPath();
    x.roundRect(a, b, w, h, q);
    x.fill();
  }, ci = (a, b, q, f) => {
    x.fillStyle = f;
    x.beginPath();
    x.arc(a, b, q, 0, 7);
    x.fill();
  }, scene = (a, b, w, h) => {
    const g = zIm[PICS[dim][i % zN(dim)]];
    x.fillStyle = "#8884";
    if (!g || !g.naturalWidth) {
      x.fillRect(a, b, w, h);
      return;
    }
    const k = Math.max(w / g.naturalWidth, h / g.naturalHeight), u = w / k, q = h / k;
    x.drawImage(g, (g.naturalWidth - u) / 2, (g.naturalHeight - q) / 2, u, q, a, b, w, h);
  }, P = 0, cap = CRED[dim]?.[i % zN(dim)] || "";
  const paint = () => {
    x.clearRect(0, 0, W, Hh);
    if (dim === 1) {
      const h = HEAD[i], live = /lofi/.test(h[0]), col = ["#FF5E5B", "#3EA6FF", "#2BA640", "#FFB800", "#A970FF", "#FF7AB8"][(h[1].length * 5 + h[1].charCodeAt(0)) % 6];
      rr(0, 0, W, Hh, 20, "#F1F1F1");
      rr(3, 3, W - 6, Hh - 6, 17, "#0F0F0F");
      x.save();
      x.beginPath();
      x.roundRect(10, 10, W - 20, 202, 12);
      x.clip();
      x.fillStyle = "#272727";
      x.fillRect(10, 10, W - 20, 202);
      const g = zIm[PICS[1][i]];
      if (g && g.naturalWidth) scene(10, 10, W - 20, 202);
      x.fillStyle = "#ffffff40";
      x.fillRect(10, 207, W - 20, 5);
      x.fillStyle = "#FF0033";
      x.fillRect(10, 207, (W - 20) * (live ? 1 : 0.15 + 0.7 * v(8)), 5);
      x.restore();
      if (live) {
        rr(W - 76, 176, 56, 23, 5, "#E00");
        x.fillStyle = "#fff";
        x.font = "800 14px Archivo,sans-serif";
        x.fillText("LIVE", W - 64, 193);
      } else if (/^Fireplace/.test(h[0])) {
        rr(W - 92, 176, 74, 23, 5, "#000c");
        x.fillStyle = "#fff";
        x.font = "700 14px Archivo,sans-serif";
        x.fillText("10:00:00", W - 84, 193);
      }
      ci(34, 248, 18, col);
      x.fillStyle = "#fff";
      x.font = "800 20px Archivo,sans-serif";
      x.textAlign = "center";
      x.fillText(h[1][0].toUpperCase(), 34, 255);
      x.textAlign = "left";
      let z = 20;
      x.font = "700 20px Archivo,sans-serif";
      while (z > 15 && x.measureText(h[0]).width > W - 82) x.font = "700 " + --z + "px Archivo,sans-serif";
      if (x.measureText(h[0]).width > W - 60) {
        const w = h[0].split(" ");
        let a = "";
        while (w.length && x.measureText(a + w[0]).width < W - 86) a += w.shift() + " ";
        x.fillText(a, 62, 238);
        x.fillText(w.join(" "), 62, 256, W - 78);
        x.fillStyle = "#AAA";
        x.font = "500 13px Archivo,sans-serif";
        x.fillText(h[1], 62, 273, W - 78);
      } else {
        x.fillText(h[0], 62, 244, W - 78);
        x.fillStyle = "#AAA";
        x.font = "500 15px Archivo,sans-serif";
        x.fillText(h[1], 62, 266, W - 78);
      }
    } else if (dim === 2) {
      const TM = ["12:09", "1:26", "2:41", "3:47", "4:58"][i % 5], bt = [41, 28, 16, 7, 2][i % 5];
      rr(0, 0, W, Hh, 34, "#3A3646");
      rr(4, 4, W - 8, Hh - 8, 31, "#000");
      x.save();
      x.beginPath();
      x.roundRect(9, 9, W - 18, Hh - 18, 27);
      x.clip();
      x.fillStyle = "#0E0D13";
      x.fillRect(0, 0, W, Hh);
      x.fillStyle = "#fff";
      x.font = "700 17px Archivo,sans-serif";
      x.fillText(TM, 26, 35);
      rr(W / 2 - 26, 18, 52, 15, 8, "#000");
      x.strokeStyle = "#fff9";
      x.lineWidth = 2;
      x.strokeRect(W - 52, 23, 25, 12);
      x.fillStyle = bt < 20 ? "#FF3040" : "#fff";
      x.fillRect(W - 50, 25, Math.max(3, 21 * bt / 50), 8);
      const g = x.createLinearGradient(20, 82, 52, 50);
      g.addColorStop(0, "#FFB347");
      g.addColorStop(0.5, "#FF3D7F");
      g.addColorStop(1, "#5B2BD6");
      x.strokeStyle = g;
      x.lineWidth = 4;
      x.beginPath();
      x.arc(36, 66, 14, 0, 7);
      x.stroke();
      ci(36, 66, 9, "#C9A6FF");
      rr(60, 60, 96, 10, 5, "#fff");
      scene(9, 92, W - 18, 218, P);
      x.fillStyle = "#FF2E55";
      x.beginPath();
      x.moveTo(36, 346);
      x.bezierCurveTo(12, 331, 18, 312, 36, 325);
      x.bezierCurveTo(54, 312, 60, 331, 36, 346);
      x.fill();
      x.strokeStyle = "#fff";
      x.lineWidth = 3.4;
      x.beginPath();
      x.arc(78, 331, 11, 0.9, 6.9);
      x.lineTo(89, 344);
      x.closePath();
      x.stroke();
      x.fillStyle = "#fff";
      x.font = "700 14px Archivo,sans-serif";
      x.fillText(cap, 24, 368, W - 48);
      x.fillStyle = "#9A94A8";
      x.font = "600 13px Archivo,sans-serif";
      x.fillText(["just checking one thing", "ok, five more minutes", "one more and then sleep", "why is it 3:47", "the sun is coming up"][i % 5], 24, 387, W - 48);
      rr(W / 2 - 34, Hh - 19, 68, 4, 2, "#fff");
      x.restore();
    } else if (dim === 3) {
      const p = POSTS[i % 6];
      rr(0, 0, W, Hh, 20, "#8FA9BD");
      rr(2, 2, W - 4, Hh - 4, 18, "#050709");
      ci(36, 38, 17, "#1D9BF0");
      x.fillStyle = "#fff";
      x.font = "800 17px Archivo,sans-serif";
      x.textAlign = "center";
      x.fillText(p[0].replace("The ", "")[0].toUpperCase(), 36, 44);
      x.textAlign = "left";
      x.font = "700 18px Archivo,sans-serif";
      x.fillText(p[0], 64, 35);
      x.fillStyle = "#8B98A5";
      x.font = '500 13px "Azeret Mono",monospace';
      x.fillText(p[1], 64, 54);
      x.fillStyle = "#fff";
      x.font = "650 " + (p[2].length > 1 ? 26 : 34) + "px Archivo,sans-serif";
      p[2].forEach((l, m2) => x.fillText(l, 24, (p[2].length > 1 ? 98 : 112) + m2 * 33, W - 48));
      x.strokeStyle = "#6B7785";
      x.lineWidth = 2;
      for (let k = 0; k < 4; k++) {
        x.beginPath();
        x.arc(32 + k * 88, Hh - 17, 5, 0, 7);
        x.stroke();
        x.fillStyle = "#2B333B";
        x.beginPath();
        x.roundRect(44 + k * 88, Hh - 20, 22, 6, 3);
        x.fill();
      }
    } else {
      x.save();
      x.beginPath();
      x.roundRect(0, 0, W, Hh - 44, 26);
      x.clip();
      scene(0, 0, W, Hh - 44, P);
      x.restore();
      rr(W - 86, 14, 72, 36, 18, "#E60023");
      x.fillStyle = "#fff";
      x.font = "700 17px Archivo,sans-serif";
      x.fillText("Save", W - 70, 38);
      x.fillStyle = "#222";
      x.font = "600 17px Archivo,sans-serif";
      x.fillText(cap, 8, Hh - 18);
    }
  };
  paint();
  const m = new $i(c);
  m.anisotropy = 4;
  if (dim === 1) {
    const k = PICS[1][i];
    (zYw[k] = zYw[k] || []).push(() => {
      paint();
      m.needsUpdate = true;
    });
  } else zReady.then(() => setTimeout(() => {
    paint();
    m.needsUpdate = true;
  }, i * 35));
  return m;
}
_e ? _g() : (Wn.classList.remove("introing", "paper"), Wn.classList.add("nogl", "night"));
function _g() {
  let i = Math.min(devicePixelRatio || 1, oi() ? 1.5 : 2);
  _e.setPixelRatio(i), _e.autoClear = false;
  let t = new _s(), e = new He(70, 1, 0.05, 200), n = {
    uBend: { value: 0 },
    uT: { value: 0 },
    uAX: { value: me.bend[0] },
    uAY: { value: me.bend[1] },
    uTw: { value: 0 },
    uPh: { value: [0, 1, 0.4, 2] },
    uSh: { value: [1, 1, 2] },
    uR: { value: 0 },
    uRim: { value: 1 },
    uWp: { value: 0 },
    uC: { value: [0, 0] },
    uCn: { value: [0, 0] },
    uVw: { value: [1, 1] },
    uDi: { value: 1 },
    uInkA: { value: [1, 1, 1] },
    uInkB: { value: [1, 1, 1] },
    uHotA: { value: [1, 0, 0] },
    uHotB: { value: [1, 0, 0] },
    gA0: { value: [0, 0, 0] },
    gA1: { value: [0, 0, 0] },
    gA2: { value: [0, 0, 0] },
    gB0: { value: [0, 0, 0] },
    gB1: { value: [0, 0, 0] },
    gB2: { value: [0, 0, 0] },
    uHA: { value: 1 },
    uHB: { value: 1 },
    pA: { value: 0 },
    pB: { value: 0 },
    uCalm: { value: 1 }
  }, s = 48, r = 56, a = 2.4, o = 4.2, l = s * a;
  const ZW = "uniform float uOff,uLen,uPx,uStr,uPulse;float warp(float z){float k=clamp((z+9.0)/9.0,0.0,1.0);return z+60.0*pow(k,6.0);}";
  const dp = [], dq = [], dx = [], lp = [];
  for (let D = 0; D < s; D++) {
    for (let J = 0; J < r; J++) {
      const t2 = J / r * Math.PI * 2, v = dp.length / 3;
      for (const [en0, sd] of [[0, -1], [0, 1], [1, -1], [1, 1]]) {
        dp.push(Math.cos(t2) * o, Math.sin(t2) * o, -D * a);
        dq.push(en0 * 2 - 1, sd, D % 2 === 0 && (J + D * 2) % 14 === 0 ? 1 : 0);
      }
      dx.push(v, v + 1, v + 2, v + 2, v + 1, v + 3);
    }
    if (D % 6 === 0) for (let J = 0; J < 120; J++) for (const q of [J, J + 1]) {
      const t2 = q / 120 * Math.PI * 2;
      lp.push(Math.cos(t2) * o, Math.sin(t2) * o, -D * a);
    }
  }
  let _ = { uniforms: { ...n, uOff: { value: 0 }, uLen: { value: l }, uPx: { value: 600 }, uInk: { value: 1 }, uStr: { value: 0.07 }, uPulse: { value: -200 } } };
  const FR = `${PF}uniform float uCalm,pA,pB;varying float vA;varying float vHot;void main(){float m=prt();if(mix(step(2.5,pA)*step(pA,3.5),step(2.5,pB)*step(pB,3.5),m)>.5)discard;float ig=mix(step(1.5,pA)*step(pA,2.5),step(1.5,pB)*step(pB,2.5),m);gl_FragColor=vec4(mix(mix(uInkA,uInkB,m),mix(uHotA,uHotB,m),vHot),vA*(.78+.22*uCalm)*(1.0-.86*ig));}`;
  const sky = new tn(new xi(2, 2), new en({ depthTest: false, depthWrite: false, transparent: true, uniforms: n, vertexShader: "void main(){gl_Position=vec4(position.xy,0.0,1.0);}", fragmentShader: `${PF}uniform float uDi,pA,pB;uniform vec3 gA0,gA1,gA2,gB0,gB1,gB2;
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
    gl_FragColor=vec4(c,1.0);}` }));
  sky.frustumCulled = false;
  sky.renderOrder = -10;
  t.add(sky);
  const zWg = (() => {
    const A2 = 112, Z2 = [];
    for (let z = -78; z < 7; z += z < -30 ? 2 : 1) Z2.push(z);
    Z2.push(8);
    const p2 = [], u = [], x2 = [];
    Z2.forEach((z, j2) => {
      for (let q = 0; q <= A2; q++) {
        const a2 = q / A2 * Math.PI * 2;
        p2.push(Math.cos(a2) * o * 1.14, Math.sin(a2) * o * 1.14, z);
        u.push(q / A2);
        if (j2 && q < A2) {
          const v = (j2 - 1) * (A2 + 1) + q;
          x2.push(v, v + 1, v + A2 + 1, v + A2 + 1, v + 1, v + A2 + 2);
        }
      }
    });
    const y2 = new Ye();
    y2.setAttribute("position", new Pe(new Float32Array(p2), 3));
    y2.setAttribute("aU", new Pe(new Float32Array(u), 1));
    y2.setIndex(x2);
    return y2;
  })(), zWv0 = `attribute float aU;varying vec3 vWP;varying vec2 vL;uniform float uCo,uRd;varying float vU,vW,vZ;${Nh}
     void main(){vU=aU;vZ=position.z;vW=position.z-uCo;vec3 p=position;p.xy=tube(p.xy,p.z)*uRd;vL=p.xy;p.xy+=bend(p.z);vWP=p;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(p,1.0));}`, zWall = (fs) => {
    const m = new tn(zWg, new en({ transparent: true, side: sn, uniforms: { ...n, uCo: { value: 0 }, uRd: { value: 1 }, uPg: { value: 0 } }, vertexShader: zWv0, fragmentShader: fs }));
    m.frustumCulled = false;
    m.renderOrder = -5;
    m.visible = false;
    t.add(m);
    return m;
  }, zCom = zWall(`${PF}uniform float uDi,pA,pB,uIg,uSc,uDo;uniform sampler2D tC,tS,tV;uniform float uHs,uHv,uVt;uniform vec2 uAr;varying float vU,vW,vZ;varying vec3 vWP;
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
    gl_FragColor=vec4(c,sw);}`);
  zCom.material.uniforms.tC = { value: zFeed() };
  zCom.material.uniforms.uIg = { value: 0 };
  zCom.material.uniforms.uSc = { value: 0 };
  zCom.material.uniforms.uDo = { value: 0 };
  const zDoom = { p: 0, d: 0 };
  const zFast = zWall(`${PF}uniform float uDi,pA,pB,uPg;varying float vU,vW,vZ;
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
    gl_FragColor=vec4(c,sw);}`), zRb = [0, 1].map((v) => {
    const m = zWall(`${PF}uniform float uDi,pA,pB,uV;varying float vU,vW,vZ;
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
    m.material.uniforms.uV = { value: v };
    m.material.uniforms.uRd.value = v ? 0.62 : 0.92;
    m.material.depthWrite = false;
    m.renderOrder = v ? 1 : -4;
    return m;
  }), zIce = zWall(`precision highp float;${PF}uniform float uDi,pA,pB,uXo;uniform highp vec3 uSh;uniform sampler2D tL;uniform vec3 uA1,uA2;varying vec3 vWP;varying vec2 vL;varying float vU,vW,vZ;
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
    gl_FragColor=vec4(c,sw);}`), zPix = zWall(`precision highp float;${PF}uniform float uDi,pA,pB,uSk;uniform highp vec3 uSh;uniform sampler2D tP;uniform vec3 uS0,uS1;varying vec3 vWP;varying vec2 vL;varying float vU,vW,vZ;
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
    gl_FragColor=vec4(c,sw);}`), zPsy = zWall(`${PF}uniform float uDi,pA,pB,uPg;varying float vU,vW,vZ;varying vec3 vWP;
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
    gl_FragColor=vec4(c,sw);}`), zFlu = zWall(`${PF}uniform float uDi,pA,pB;uniform sampler2D tP;varying float vU,vW,vZ;varying vec3 vWP;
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
    gl_FragColor=vec4(c,sw);}`);
  zFlu.material.uniforms.tP = { value: zAtlas() };
  const zBurst = new tn(new xi(2, 2), new en({ depthTest: false, depthWrite: false, transparent: true, uniforms: { ...n, uFl: { value: 0 }, uFt: { value: 0 }, uNt: { value: 0 } }, vertexShader: "void main(){gl_Position=vec4(position.xy,0.0,1.0);}", fragmentShader: `${PF}uniform float uDi,uFl,uFt,uNt;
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
     vec3 col=bg*night+c*(1.15);gl_FragColor=vec4(min(col/max(A,.001),vec3(1.0)),A);}` }));
  const zPostU = { tS: { value: null }, uRs: { value: [1, 1] }, uO: { value: [0, 0] }, uSz: { value: [1, 1] }, uG: { value: 0 }, uPr: { value: 0 }, uC: n.uC, uDi: n.uDi, uT: n.uT }, zPostS = new _s();
  let zRT = null;
  {
    const q0 = new tn(new xi(2, 2), new en({ depthTest: false, depthWrite: false, uniforms: zPostU, vertexShader: "void main(){gl_Position=vec4(position.xy,0.0,1.0);}", fragmentShader: `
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
    vec3 c=sum/wt;c*=1.0-.07*uG*step(.5,fract(gl_FragCoord.y*.25));gl_FragColor=vec4(c,1.0);}` }));
    q0.frustumCulled = false;
    zPostS.add(q0);
  }
  function zDraw(ss) {
    if (zGl < 6e-3 && zPr < 6e-3) {
      _e.clear();
      _e.render(t, e);
      return;
    }
    const W = dg.width, Hh = dg.height;
    if (!zRT) zRT = new je(W, Hh, { samples: zSlow > 0.022 ? 0 : 4 });
    if (zRT.width !== W || zRT.height !== Hh) zRT.setSize(W, Hh);
    const x0 = Math.floor(H.x * i), y0 = Math.floor(ss * i), w0 = Math.floor(H.w * i), h0 = Math.floor(H.h * i);
    zRT.viewport.set(x0, y0, w0, h0);
    zRT.scissor.set(x0, y0, w0, h0);
    zRT.scissorTest = true;
    _e.setRenderTarget(zRT);
    _e.clear();
    _e.render(t, e);
    _e.setRenderTarget(null);
    zPostU.tS.value = zRT.texture;
    zPostU.uRs.value = [W, Hh];
    zPostU.uO.value = [x0, y0];
    zPostU.uSz.value = [w0, h0];
    zPostU.uG.value = zGl;
    zPostU.uPr.value = zPr;
    _e.clear();
    _e.render(zPostS, e);
  }
  zBurst.frustumCulled = false;
  zBurst.renderOrder = 1e3;
  zBurst.visible = false;
  t.add(zBurst);
  const FADE = "float d=-mv.z;float f=clamp(1.0-(d-5.0)/66.0,0.0,1.0);vHot=1.0-smoothstep(0.0,2.6,abs(p.z-uPulse));";
  const dg0 = new Ye();
  dg0.setAttribute("position", new Pe(new Float32Array(dp), 3));
  dg0.setAttribute("aE", new Pe(new Float32Array(dq), 3));
  dg0.setIndex(dx);
  const dots = new tn(dg0, new en({ transparent: true, depthWrite: false, side: sn, uniforms: _.uniforms, vertexShader: `attribute vec3 aE;varying float vA;varying float vHot;varying vec2 vC;${ZW}${Nh}
   void main(){vec3 p=position;p.z=warp(mod(p.z+uOff,uLen)-uLen);p.xy=tube(p.xy,p.z)+bend(p.z);vec4 mv=modelViewMatrix*vec4(p,1.0);${FADE}
    vHot=max(vHot,aE.z);vC=aE.xy;mv.xy+=aE.xy*max(.032+.026*aE.z,.8*max(d,.1)/uPx);vA=f*sqrt(f);gl_Position=lens(projectionMatrix*mv);}`, fragmentShader: FR.replace("void main(){", "varying vec2 vC;void main(){float q=length(vC);if(q>1.0)discard;").replace("vA*(.5", "(1.0-smoothstep(.78,1.0,q))*vA*(.5") }));
  const lg0 = new Ye();
  lg0.setAttribute("position", new Pe(new Float32Array(lp), 3));
  const loops = new ys(lg0, new en({ transparent: true, depthWrite: false, uniforms: _.uniforms, vertexShader: `varying float vA;varying float vHot;${ZW}${Nh}
   void main(){vec3 p=position;p.z=warp(mod(p.z+uOff,uLen)-uLen);p.xy=tube(p.xy,p.z)+bend(p.z);vec4 mv=modelViewMatrix*vec4(p,1.0);${FADE}vA=f*.38;gl_Position=lens(projectionMatrix*mv);}`, fragmentShader: FR }));
  dots.frustumCulled = loops.frustumCulled = false;
  t.add(loops);
  {
    const wp = [], wa = [], wx = [], rp = [], ra = [], N2 = 28;
    for (let D = 0; D < s; D++) {
      for (let J = 0; J < N2; J++) {
        const h = ve(D * 3 + 1, J * 5 + 2);
        if (h > 0.17) continue;
        const c = wp.length / 3;
        for (const [u, v] of [[0.06, 0.05], [0.94, 0.05], [0.06, 0.95], [0.94, 0.95]]) {
          const t2 = (J + u) / N2 * Math.PI * 2;
          wp.push(Math.cos(t2) * o, Math.sin(t2) * o, -D * a);
          wa.push(v * a, 0.05 + 0.17 * ve(D, J), ve(J, D) * 6.28);
        }
        wx.push(c, c + 1, c + 2, c + 2, c + 1, c + 3);
      }
      for (let J = 0; J < 14; J++) {
        const t2 = J / 14 * Math.PI * 2;
        for (const v of [0, 1]) {
          rp.push(Math.cos(t2) * o, Math.sin(t2) * o, -D * a);
          ra.push(v * a, 0.2, -1);
        }
      }
    }
    const mk = (p2, q, ix) => {
      const y2 = new Ye();
      y2.setAttribute("position", new Pe(new Float32Array(p2), 3));
      y2.setAttribute("aP", new Pe(new Float32Array(q), 3));
      ix && y2.setIndex(ix);
      return y2;
    };
    const mt2 = new en({ transparent: true, depthWrite: false, side: sn, uniforms: _.uniforms, vertexShader: `attribute vec3 aP;uniform float uCalm;varying float vA;varying float vHot;${ZW}${Nh}
    void main(){vec3 p=position;p.z=warp(mod(p.z+uOff,uLen)-uLen-aP.x);p.xy=tube(p.xy,p.z)+bend(p.z);vec4 mv=modelViewMatrix*vec4(p,1.0);${FADE}
     vHot*=.8;vA=f*aP.y*(aP.z<0.0?2.6-1.6*uCalm:uCalm)*(aP.z<0.0?1.0:clamp((d-5.0)/9.0,0.0,1.0))*(aP.z<0.0?1.0:.55+.45*sin(uT*1.3+aP.z)+vHot*2.0);gl_Position=lens(projectionMatrix*mv);}`, fragmentShader: FR });
    const pn = new tn(mk(wp, wa, wx), mt2), rl = new ys(mk(rp, ra), mt2);
    pn.frustumCulled = rl.frustumCulled = false;
    t.add(pn);
    t.add(rl);
  }
  t.add(dots);
  const lathe = (pf, N2, ro0 = 0, close = 0) => {
    const p2 = [], m = [], ln = [], P2 = (q, k2) => {
      const t2 = k2 / N2 * Math.PI * 2 + ro0;
      return [Math.cos(t2) * q[0], q[1], Math.sin(t2) * q[0]];
    }, L2 = pf.length;
    const tri = (A2, B, C2) => {
      const u = B.map((v2, q) => v2 - A2[q]), v = C2.map((w2, q) => w2 - A2[q]);
      const c = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], l2 = Math.hypot(...c);
      if (l2 < 1e-6) return;
      for (const w2 of [A2, B, C2]) {
        p2.push(...w2);
        m.push(c[0] / l2, c[1] / l2, c[2] / l2);
      }
    };
    for (let q = 0; q < (close ? L2 : L2 - 1); q++) {
      const a2 = pf[q], b2 = pf[(q + 1) % L2];
      for (let k2 = 0; k2 < N2; k2++) {
        const A2 = P2(a2, k2), B = P2(a2, k2 + 1), C2 = P2(b2, k2), D = P2(b2, k2 + 1);
        tri(A2, C2, B);
        tri(B, C2, D);
        if (N2 <= 6 && (a2[0] || b2[0]) && !(a2[1] === b2[1] && (!a2[0] || !b2[0]))) ln.push(...A2, ...C2);
      }
    }
    if (N2 <= 6 || L2 < 9) {
      for (const q of pf) if (q[0] > 0.01) for (let k2 = 0; k2 < N2; k2++) ln.push(...P2(q, k2), ...P2(q, k2 + 1));
    }
    const f2 = new Ye(), e0 = new Ye();
    f2.setAttribute("position", new Pe(new Float32Array(p2), 3));
    f2.setAttribute("aN", new Pe(new Float32Array(m), 3));
    e0.setAttribute("position", new Pe(new Float32Array(ln), 3));
    e0.setAttribute("aN", new Pe(new Float32Array(ln.length), 3));
    return { f: f2, e: e0, lines: ln.length > 0 };
  };
  const ball = Array.from({ length: 13 }, (q, k2) => [Math.sin(k2 / 12 * Math.PI) * 0.8, Math.cos(k2 / 12 * Math.PI) * 0.8]);
  const SOL = {
    1: [lathe([[0, 0.3], [1, 0.3], [1, -0.3], [0, -0.3]], 3), lathe([[0, 0.12], [1, 0.12], [1, -0.12], [0, -0.12]], 4, Math.PI / 4)],
    2: [lathe([[1, 0.2], [1, -0.2], [0.68, -0.2], [0.68, 0.2]], 36, 0, 1), lathe(ball, 20)],
    3: [lathe([[0, 1.1], [0.72, 0], [0, -1.1]], 4), lathe([[0, 1.5], [0.34, 0.5], [0.34, -0.5], [0, -1.5]], 4)],
    4: [lathe([[0, 1], [0.62, 1], [0.52, 0.78], [0.24, 0.62], [0.3, 0.08], [0.56, -0.08], [0.05, -0.12], [0, -1.1]], 18), lathe([[0, 0.34], [0.85, 0.34], [0.85, -0.34], [0, -0.34]], 6)]
  };
  const sm = [0, 1].map((q) => {
    const u = { ...n, sd: { value: q }, cF: { value: [1, 1, 1] }, cS: { value: [1, 1, 1] }, cL: { value: [1, 1, 1] } }, V2 = `attribute vec3 aN;varying float vL;varying float vF;${Nh}
     void main(){vec4 mv=modelViewMatrix*vec4(position,1.0);vec3 k=normalize(normalMatrix*(aN+vec3(1e-5)));vL=abs(dot(k,normalize(vec3(.35,.75,.55))));vF=clamp(1.0-(-mv.z-46.0)/30.0,0.0,1.0);gl_Position=lens(projectionMatrix*mv);}`, G2 = `${PF}uniform float sd;uniform vec3 cF,cS,cL;varying float vL;varying float vF;void main(){float sw=prt();sw=sd>.5?sw:1.0-sw;if(sw<.01)discard;`;
    return {
      u,
      f: new en({ transparent: true, side: sn, polygonOffset: true, polygonOffsetFactor: 1.5, polygonOffsetUnits: 2, uniforms: u, vertexShader: V2, fragmentShader: G2 + "gl_FragColor=vec4(mix(cS,cF,smoothstep(.1,.9,vL)),vF*sw);}" }),
      l: new en({ transparent: true, depthWrite: false, uniforms: u, vertexShader: V2, fragmentShader: G2 + "gl_FragColor=vec4(cL,vF*sw);}" })
    };
  });
  const GN = 9, GS = 8.4, zGal = [0, 1].map((q) => Array.from({ length: GN }, (_0, j2) => {
    const m = new tn(new xi(1, 1, 10, 8), new en({ transparent: true, depthWrite: false, side: sn, uniforms: { ...n, sd: { value: q }, tx: { value: null }, op: { value: 0 }, rf: { value: 0 }, gs: { value: 0 }, gt: { value: 0 }, as: { value: 1 }, kx: { value: 0 }, uA1: { value: new U() }, uA2: { value: new U() } }, vertexShader: `varying vec2 vU;varying vec3 vP;${Nh}
     void main(){vU=uv;vP=(modelMatrix*vec4(position,1.0)).xyz;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(position,1.0));}`, fragmentShader: `${PF}uniform float sd,op,rf,gs,gt,as,kx;uniform vec3 uA1,uA2;uniform sampler2D tx;varying vec2 vU;varying vec3 vP;void main(){float sw=prt();sw=sd>.5?sw:1.0-sw;if(sw<.01)discard;
      if(rf>.5){vec2 e=smoothstep(vec2(0.0),vec2(.2),vU)*smoothstep(vec2(0.0),vec2(.2),1.0-vU);gl_FragColor=vec4(0.0,0.0,0.0,e.x*e.y*.5*op*sw);return;}
      vec4 c=texture2D(tx,vU);
      if(gs>.5){/* glass: a lit rim that splits into colour, and a slow sheen sliding across */
        vec2 h=vec2(as,1.0)*.5-.012,p=(vU-.5)*vec2(as,1.0),q=abs(p)-h+.09;float d=length(max(q,0.0))+min(max(q.x,q.y),0.0)-.09;float in0=1.0-smoothstep(-.004,.004,d);
        float up=.45+.55*smoothstep(-.6,.6,dot(p,vec2(-.7,1.0)));vec3 rim=vec3(exp(-abs(d+.006)*70.0),exp(-abs(d+.014)*70.0),exp(-abs(d+.022)*70.0))*up;
        float x0=fract(gt)*3.4-1.2,sh=smoothstep(.16,0.0,abs(p.x+p.y*.55-x0))*.17+smoothstep(.03,0.0,abs(p.x+p.y*.55-x0-.24))*.14;float inner=exp(d*9.0)*.16;
        vec3 g0=mix(vec3(.1,.16,.24),vec3(.34,.47,.62),smoothstep(-.5,.5,p.y));float a=in0*.3;vec3 o=mix(g0,c.rgb,c.a);a=max(a,c.a*in0);o+=rim*vec3(.95,1.0,1.1)+(sh+inner)*in0;a=clamp(a+max(rim.r,max(rim.g,rim.b))*.9+(sh+inner)*in0,0.0,1.0);gl_FragColor=vec4(o,a*sw*op);return;}
      if(kx>.5){vec3 a=vP-uA1,b=vP-uA2;a.z*=.7;b.z*=.7;float la=exp(-dot(a,a)/38.0),lb=exp(-dot(b,b)/38.0);vec2 q=abs((vU-.5)*vec2(2.11,1.0))-vec2(1.055,.5)+.1;float d=length(max(q,0.0))+min(max(q.x,q.y),0.0)-.1;
        vec3 n0=mix(vec3(1.0,.08,.5),vec3(.0,.82,.95),smoothstep(-.12,.12,la-lb))*max(la,lb);c.rgb+=n0*(exp(d*34.0)*2.4+exp(d*7.0)*.55+.05)+vec3(1.0)*exp(-abs(d+.012)*90.0)*max(la,lb)*.6;}
      gl_FragColor=vec4(c.rgb,sw*c.a*op);}` }));
    m.visible = false;
    m.frustumCulled = false;
    m.renderOrder = 2;
    t.add(m);
    const f2 = new tn(m.geometry, m.material.clone());
    for (const u in n) f2.material.uniforms[u] = n[u];
    f2.material.uniforms.rf.value = 1;
    f2.visible = false;
    f2.frustumCulled = false;
    f2.renderOrder = 1;
    t.add(f2);
    return { m, f: f2, j: j2, b: 0, k: 0 };
  }));
  let zGT = {}, zSeen = {};
  const zGTex = (k2) => zGT[k2] = zGT[k2] || Array.from({ length: zN(k2) }, (_0, j2) => zTile(k2, j2));
  function zGalPal(k2, c) {
    const q = c === "A" ? 0 : 1, on = k2 === 1;
    for (const g of zGal[q]) {
      if (on && g.k !== k2) {
        g.b = -11 - g.j * GS;
        g.p = g.j + (zSeen[k2] || 0);
        g.k = k2;
      }
      if (q === 0 && on) {
        const o0 = zGal[1][g.j];
        if (o0.k === k2 && zTg === -1 && zSwap) {
          g.b = o0.b;
          g.p = o0.p;
        }
      }
      g.k = on ? k2 : 0;
      g.m.visible = on;
      if (!on) g.f.visible = false;
      if (on) {
        const T2 = zGTex(k2);
        g.m.material.uniforms.tx.value = T2[g.p % T2.length];
      }
    }
  }
  function zLay(k2, p2) {
    const w2 = oi() ? 0.8 : 1, L2 = [Math.PI, 0, -Math.PI / 2][p2 % 3];
    return k2 === 1 ? [L2, 9.2 * w2, 6.92 * w2] : k2 === 2 ? [p2 % 2 ? 0 : Math.PI, 3.7 * w2, 7.26 * w2] : k2 === 3 ? [L2, 8.6 * w2, 4.07 * w2] : [L2, 4.1 * w2, 6.06 * w2];
  }
  const zWallAt = (a2, z, o0) => {
    const h = n.uSh.value, q = (b0) => {
      const c = Math.abs(Math.cos(b0)) / h[0] + 1e-4, i0 = Math.abs(Math.sin(b0)) / h[1] + 1e-4;
      return 4.2 * Math.pow(Math.pow(c, h[2]) + Math.pow(i0, h[2]), -1 / h[2]);
    }, w2 = n.uTw.value * Math.max(0, -z) * 0.03, R2 = q(a2), R1 = q(a2 + 0.02), R0 = q(a2 - 0.02);
    let tx = Math.cos(a2 + 0.02 + w2) * R1 - Math.cos(a2 - 0.02 + w2) * R0, ty = Math.sin(a2 + 0.02 + w2) * R1 - Math.sin(a2 - 0.02 + w2) * R0;
    const l0 = Math.hypot(tx, ty);
    o0.x = Math.cos(a2 + w2) * R2;
    o0.y = Math.sin(a2 + w2) * R2;
    o0.tx = tx / l0;
    o0.ty = ty / l0;
    o0.nx = -ty / l0;
    o0.ny = tx / l0;
    return o0;
  };
  const zW0 = {}, gX = new U(), gY = new U(), gN = new U(), gF = new U();
  const zGz = (z) => z + 60 * Math.pow(ro((z + 3.5) / 3.5), 4);
  function zGallery(J, at, an) {
    const v = { x: 0, y: 0 };
    for (const q of [0, 1]) for (const g of zGal[q]) {
      if (!g.k) continue;
      const mv = zTg >= 0;
      g.b += J * (q === 0 && mv && zBz ? Math.max(14, ye * 0.6) : g.k === 1 ? 14 : g.k === 3 ? 11 : 12);
      if (g.b > 0) {
        g.b -= GN * GS;
        if (q === 0) zSeen[g.k] = (g.p + 1) % zN(g.k);
        g.p += GN;
        const T2 = zGTex(g.k);
        g.m.material.uniforms.tx.value = T2[g.p % T2.length];
      }
      const e0 = q === 1 ? 1 - zPo : 0, z = zGz(g.b) - (zBz ? e0 * e0 * 60 : e0 * e0 * 30), L0 = zLay(g.k, g.p);
      Ti(z, at, an, v);
      const f2 = ro((e.position.z - z - 0.5) / 1) * ro((50 + z) / 15);
      {
        const v2 = { x: 0, y: 0 };
        Ti(z - 2, at, an, v2);
        zWallAt(L0[0], z, zW0);
        gF.set((v2.x - v.x) / 2, (v2.y - v.y) / 2, -1).normalize();
        gN.set(zW0.nx, zW0.ny, 0);
        gN.addScaledVector(gF, -gN.dot(gF)).normalize().normalize();
        if (Math.abs(zW0.nx) > 0.5) {
          const u0 = zW0.ty > 0 ? 1 : -1;
          gY.set(zW0.tx * u0, zW0.ty * u0, 0);
          gY.addScaledVector(gN, -gY.dot(gN)).normalize();
          gX.crossVectors(gY, gN);
        } else {
          const u0 = zW0.tx > 0 ? 1 : -1;
          gX.set(zW0.tx * u0, zW0.ty * u0, 0);
          gX.addScaledVector(gN, -gX.dot(gN)).normalize();
          gY.crossVectors(gN, gX);
        }
        L.makeBasis(gX, gY, gN);
        g.m.quaternion.setFromRotationMatrix(L);
        const bob = Math.sin(at * 0.8 + g.p * 1.7), off = (g.k === 1 || g.k === 3 ? 0.85 : 1) + bob * 0.07;
        g.m.position.set(zW0.x + zW0.nx * off + v.x, zW0.y + zW0.ny * off + v.y, z);
        g.m.scale.set(L0[1], L0[2], 1);
        const mu = g.m.material.uniforms;
        mu.op.value = f2;
        mu.gs.value = 0;
        mu.gt.value = at * 0.16 + g.p * 0.37 + z * 0.02;
        mu.as.value = L0[1] / L0[2];
        g.f.visible = g.m.visible;
        g.f.quaternion.copy(g.m.quaternion);
        g.f.position.set(zW0.x + zW0.nx * 0.05 + v.x, zW0.y + zW0.ny * 0.05 + v.y, z - 0.25);
        g.f.scale.set(L0[1] * 1.13, L0[2] * 1.15, 1);
        g.f.material.uniforms.op.value = f2 * (g.k === 3 ? 0.55 : 1);
      }
      g.m.renderOrder = 2 + (z + 80) * 0.01;
    }
  }
  {
    const U0 = zPix.material.uniforms;
    U0.uS0 = { value: new U() };
    U0.uS1 = { value: new U() };
    U0.uSk = { value: 1 };
    const c = document.createElement("canvas");
    c.width = 1024;
    c.height = 256;
    const m = new $i(c);
    m.colorSpace = "";
    m.anisotropy = 8;
    m.wrapS = 1e3;
    m.magFilter = 1006;
    m.minFilter = 1008;
    U0.tP = { value: m };
    const g = new Image();
    g.onload = () => {
      c.getContext("2d").drawImage(g, 0, 0);
      m.needsUpdate = true;
      try {
        _e.initTexture(m);
      } catch {
      }
    };
    g.src = "media/wall.webp";
  }
  function zShade(at, an, on) {
    if (!on) return;
    const v = { x: 0, y: 0 }, z = gt.position.z - (oi() ? 6.5 : 5.8), w2 = zWallAt(zA, z, {}), U0 = zPix.material.uniforms;
    Ti(z, at, an, v);
    U0.uS0.value.set(v.x + w2.x * 1.14 + w2.tx * 2.7, v.y + w2.y * 1.14 + w2.ty * 2.7, z);
    U0.uS1.value.set(w2.tx, w2.ty, 0);
    U0.uSk.value = gt.scale.x * 2.3;
  }
  const zRe = { p: 0, v: [], s: [], q: 0, was: false, t: -1 };
  {
    const U0 = zCom.material.uniforms;
    U0.tS = { value: null };
    U0.tV = { value: null };
    U0.uHs = { value: 0 };
    U0.uHv = { value: 0 };
    U0.uVt = { value: 0 };
    U0.uAr = { value: [0, 1] };
    setTimeout(() => requestAnimationFrame(() => {
      for (const k2 of [0, 1]) {
        const g = new Image();
        g.onload = () => {
          const w2 = document.createElement("canvas");
          w2.width = g.naturalWidth;
          w2.height = g.naturalHeight;
          w2.getContext("2d").drawImage(g, 0, 0);
          const m = new $i(w2);
          m.colorSpace = "";
          m.anisotropy = 8;
          zRe.s[k2] = m;
          try {
            _e.initTexture(m);
          } catch {
          }
        };
        g.src = "media/still" + k2 + ".webp";
      }
    }), 1500);
  }
  function zReelGet(p2) {
    if (zRe.v[p2] || zRe.q) return;
    const v = document.createElement("video");
    v.muted = v.loop = v.playsInline = true;
    v.setAttribute("muted", "");
    v.setAttribute("playsinline", "");
    v.preload = "auto";
    v.width = 936;
    v.height = 1664;
    const o2 = { v, m: null };
    zRe.v[p2] = o2;
    v.onloadeddata = () => {
      const m = new $i(v);
      m.colorSpace = "";
      m.flipY = false;
      m.generateMipmaps = false;
      m.minFilter = m.magFilter = 1006;
      o2.m = m;
    };
    v.onerror = () => setTimeout(() => zRe.v[p2] = null, 3e3);
    v.src = "media/reels" + p2 + ".mp4";
    v.load();
  }
  function zReels(J, on) {
    const U0 = zCom.material.uniforms;
    if (!on && zRe.was) {
      const o3 = zRe.v[zRe.p];
      if (o3) o3.v.pause();
      U0.uHv.value = 0;
      if (!zBq && zRe.t >= 0) zRe.p = (zRe.p + 1) % 2;
      zRe.t = -1;
    }
    zRe.was = on;
    if (!zBq && (zCur === 1 || zTg === 1 || on)) zReelGet(zRe.p);
    if (!on) return;
    const S2 = zRe.s[zRe.p];
    U0.tS.value = S2 || null;
    U0.uHs.value = S2 ? 1 : 0;
    U0.uAr.value = [Math.cos(zA), Math.sin(zA)];
    const o2 = zRe.v[zRe.p];
    if (!o2 || !o2.m || zBq) return;
    if (o2.v.paused) {
      const p2 = o2.v.play();
      p2 && p2.catch(() => {
      });
    }
    const t2 = o2.v.currentTime, fr = Math.floor(t2 * 16.667);
    if (o2.v.readyState > 1 && fr !== zRe.t) {
      zRe.t = fr;
      o2.m.needsUpdate = true;
    }
    U0.tV.value = o2.m;
    U0.uVt.value = t2 / (o2.v.duration || 3.6);
    if (t2 > 0) U0.uHv.value = Math.min(1, U0.uHv.value + J * 3);
  }
  window.__reel = () => {
    const o2 = zRe.v[zRe.p];
    return [zRe.p, zRe.s.filter(Boolean).length, o2 ? o2.v.readyState : -1, o2 ? +o2.v.currentTime.toFixed(2) : -1, zCom.material.uniforms.uHv.value];
  };
  {
    zIce.material.uniforms.tL = { value: zWords() };
    zIce.material.uniforms.uXo = { value: 0 };
  }
  zIce.material.uniforms.uA1 = { value: new U() };
  zIce.material.uniforms.uA2 = { value: new U() };
  const zPxl = { "shades": "SSSSSSSSSSSSSSSS/.SSwSSSS.SSwSSSS/.SwSSSSS.SwSSSSS/.SSSSSSS.SSSSSSS/..SSSSS...SSSSS.", "key": "SSSSSSSSSSSS/SwwwwwwwwwwS/SwssssssssaS/SwssSSSSssaS/SwssSsssssaS/SwssSSSsssaS/SwssSsssssaS/SwssSsssssaS/SwssssssssaS/SaaaaaaaaaaS/SAAAAAAAAAAS/SSSSSSSSSSSS", "up": ".....SS...../....SrrS..../...SrrrrS.../..SrrrrrrS../.SrrrrrrrrS./SrrrrrrrrrrS/SSSSrrrrSSSS/...SrrrrS.../...SrrrrS.../...SrrrrS.../...SSSSSS..." }, zVc = { "S": "#17130F", "n": "#6D482F", "Y": "#FFD635", "y": "#FFF3A8", "o": "#FFA800", "w": "#FFFFFF", "s": "#D4D7D9", "a": "#9A9EA3", "A": "#5A5C60", "r": "#FF4500", "b": "#3690EA", "p": "#FF99AA" };
  const zGeo = (P2, N2, C2, I) => {
    const g = new Ye();
    g.setAttribute("position", new Pe(new Float32Array(P2), 3));
    g.setAttribute("aN", new Pe(new Float32Array(N2), 3));
    g.setAttribute("aC", new Pe(new Float32Array(C2), 3));
    g.setIndex(I);
    return g;
  };
  function zVoxel(name) {
    const R2 = zPxl[name].split("/"), h = R2.length, w2 = Math.max(...R2.map((q2) => q2.length)), at0 = (x2, y2) => {
      const c = (R2[y2] || "")[x2];
      return c && c !== "." ? c : 0;
    }, P2 = [], N2 = [], C2 = [], I = [], m = Math.max(w2, h), dp2 = 1.25, q = (ps, nn, c) => {
      const o2 = P2.length / 3;
      ps.forEach((p2) => {
        P2.push((p2[0] - w2 / 2) / m, (h / 2 - p2[1]) / m, p2[2] / m);
        N2.push(...nn);
        C2.push(...c);
      });
      I.push(o2, o2 + 1, o2 + 2, o2, o2 + 2, o2 + 3);
    };
    for (let y2 = 0; y2 < h; y2++) for (let x2 = 0; x2 < w2; x2++) {
      const c = at0(x2, y2);
      if (!c) continue;
      const k2 = zHex(zVc[c]);
      q([[x2, y2, dp2], [x2 + 1, y2, dp2], [x2 + 1, y2 + 1, dp2], [x2, y2 + 1, dp2]], [0, 0, 1], k2);
      q([[x2, y2, -dp2], [x2, y2 + 1, -dp2], [x2 + 1, y2 + 1, -dp2], [x2 + 1, y2, -dp2]], [0, 0, -1], k2);
      at0(x2 + 1, y2) || q([[x2 + 1, y2, dp2], [x2 + 1, y2, -dp2], [x2 + 1, y2 + 1, -dp2], [x2 + 1, y2 + 1, dp2]], [1, 0, 0], k2);
      at0(x2 - 1, y2) || q([[x2, y2, -dp2], [x2, y2, dp2], [x2, y2 + 1, dp2], [x2, y2 + 1, -dp2]], [-1, 0, 0], k2);
      at0(x2, y2 - 1) || q([[x2, y2, -dp2], [x2 + 1, y2, -dp2], [x2 + 1, y2, dp2], [x2, y2, dp2]], [0, 1, 0], k2);
      at0(x2, y2 + 1) || q([[x2, y2 + 1, dp2], [x2 + 1, y2 + 1, dp2], [x2 + 1, y2 + 1, -dp2], [x2, y2 + 1, -dp2]], [0, -1, 0], k2);
    }
    return zGeo(P2, N2, C2, I);
  }
  const zFv = `attribute vec3 aN,aC;varying vec3 vN,vC,vQ;varying vec2 vU2;${Nh}void main(){vC=aC;vU2=position.xy;vN=normalize(mat3(modelMatrix)*aN);vec4 w=modelMatrix*vec4(position,1.0);vQ=w.xyz;gl_Position=lens(projectionMatrix*viewMatrix*w);}`, zFh = `${PF}uniform float pA,pB,dk,op;varying vec3 vN,vC,vQ;varying vec2 vU2;float S(float k){return step(dk-.5,k)*step(k,dk+.5);}
    float lamb(vec3 n){return .5+.36*max(dot(n,normalize(vec3(-.35,.75,.6))),0.0)+.22*max(dot(n,normalize(vec3(.6,-.1,.8))),0.0);}float spec(vec3 n,float p){vec3 v=normalize(cameraPosition-vQ),h=normalize(v+normalize(vec3(-.35,.75,.6)));return pow(max(dot(n,h),0.0),p);}`, zFm = (dk, body, U0) => new en({ transparent: true, side: sn, uniforms: { ...n, dk: { value: dk }, op: { value: 1 }, ...U0 }, vertexShader: zFv, fragmentShader: zFh + body }), zFe = "float a=mix(S(pA),S(pB),prt())*op;if(a<.01)discard;", zFs = () => {
    const m = new tn(new xi(1, 1), new en({ transparent: true, depthWrite: false, side: sn, uniforms: { ...n, dk: { value: 0 }, op: { value: 0 } }, vertexShader: `varying vec2 vU;${Nh}void main(){vU=uv;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(position,1.0));}`, fragmentShader: `${PF}uniform float pA,pB,dk,op;varying vec2 vU;float S(float k){return step(dk-.5,k)*step(k,dk+.5);}void main(){float a=mix(S(pA),S(pB),prt())*op,d=length(vU-.5)*2.0;gl_FragColor=vec4(0.0,0.0,0.0,a*pow(1.0-smoothstep(0.0,1.0,d),1.3));}` }));
    m.renderOrder = 1;
    return m;
  };
  const zAdr = { 7: { n: 3, gap: 20, sp: 15, a: [2.5, 0.4, -2.75], s: [3.3, 3.2, 4.4] } }, zFo = {};
  function zFloatMake(d2) {
    const D = zAdr[d2];
    return ["up", "key", "shades"].map((nm, j2) => {
      const m = new tn(zVoxel(nm), zFm(7, "void main(){" + zFe + "vec3 n0=normalize(vN);gl_FragColor=vec4((vC+.05)*lamb(n0)*1.22+spec(n0,24.0)*.12,a);}", {})), f2 = zFs();
      f2.material.uniforms.dk.value = d2;
      m.renderOrder = 3;
      m.frustumCulled = f2.frustumCulled = false;
      m.visible = f2.visible = false;
      t.add(f2);
      t.add(m);
      return { m, f: f2, j: j2, b: -20 - j2 * D.gap, a: D.a[j2], s: D.s[j2] * (oi() ? 0.72 : 1) };
    });
  }
  setTimeout(() => {
    for (const d2 in zAdr) setTimeout(() => requestAnimationFrame(() => {
      zFo[d2] = zFo[d2] || zFloatMake(+d2);
      try {
        for (const g of zFo[d2]) g.m.visible = true;
        _e.compile(t, e);
        for (const g of zFo[d2]) g.m.visible = false;
      } catch {
      }
    }), d2 * 260);
  }, 3200);
  function zFloat(J, at, an) {
    const v = { x: 0, y: 0 }, w2 = {};
    for (const d2 in zAdr) {
      const D = zAdr[d2], k2 = +d2, on = zCur === k2 || zTg === k2;
      if (!on && !zFo[d2]) continue;
      if (on && !zFo[d2]) zFo[d2] = zFloatMake(k2);
      for (const g of zFo[d2]) {
        if (!on || zBq) {
          g.m.visible = g.f.visible = false;
          g.b = -20 - g.j * D.gap;
          continue;
        }
        g.b += J * D.sp;
        if (g.b > 0) g.b -= D.n * D.gap;
        const z = zGz(g.b), near = ro((z + 62) / 14);
        Ti(z, at, an, v);
        zWallAt(g.a, z, w2);
        g.m.visible = near > 0.01 && z < 6;
        g.f.visible = g.m.visible && z < 2;
        if (!g.m.visible) continue;
        g.m.material.uniforms.op.value = near;
        const R0 = 0.66 + 0.05 * Math.sin(at * 0.9 + g.j * 2);
        g.m.position.set(v.x + w2.x * R0, v.y + w2.y * R0 + Math.sin(at * 1.2 + g.j * 1.9) * 0.16, z);
        g.m.scale.setScalar(g.s);
        if (k2 === 7) g.m.rotation.set(Math.sin(at * 0.8 + g.j) * 0.25, Math.sin(at * 0.9 + g.j * 1.3) * 0.6, Math.sin(at * 0.6 + g.j * 2) * 0.2);
        L.makeBasis(gX.set(w2.tx, w2.ty, 0), gY.set(0, 0, -1), gN.set(w2.nx, w2.ny, 0));
        g.f.quaternion.setFromRotationMatrix(L);
        g.f.position.set(v.x + w2.x * 1.1, v.y + w2.y * 1.1, z - 1.1);
        g.f.scale.set(g.s * 1.75, g.s * 1.9, 1);
        g.f.material.uniforms.op.value = near * 0.62;
      }
    }
  }
  const zBtn = (() => {
    const P2 = [], N2 = [], C2 = [], tri = (a2, b2, c, k2) => {
      const u = b2.map((v2, q) => v2 - a2[q]), v = c.map((w2, q) => w2 - a2[q]), m2 = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], l2 = Math.hypot(...m2) || 1;
      for (const w2 of [a2, b2, c]) {
        P2.push(...w2);
        N2.push(m2[0] / l2, m2[1] / l2, m2[2] / l2);
        C2.push(...k2);
      }
    }, prism = (o2, z0, z1, k2, bv = 0) => {
      const n2 = o2.length, cx = o2.reduce((a2, p2) => a2 + p2[0], 0) / n2, cy = o2.reduce((a2, p2) => a2 + p2[1], 0) / n2, sc = (p2) => [cx + (p2[0] - cx) * (1 - bv), cy + (p2[1] - cy) * (1 - bv)];
      const zm = bv ? (z1 - z0) * 0.28 : 0, F2 = (z, b2) => o2.map((p2) => [...b2 ? sc(p2) : p2, z]), A2 = F2(z0, 1), B = F2(z0 + zm, 0), D = F2(z1 - zm, 0), E0 = F2(z1, 1);
      const band = (U2, V2) => {
        for (let q = 0; q < n2; q++) {
          const w2 = (q + 1) % n2;
          tri(U2[q], U2[w2], V2[w2], k2);
          tri(U2[q], V2[w2], V2[q], k2);
        }
      };
      band(B, D);
      if (bv) {
        band(A2, B);
        band(D, E0);
      }
      for (let q = 1; q < n2 - 1; q++) {
        tri(E0[0], E0[q], E0[q + 1], k2);
        tri(A2[0], A2[q + 1], A2[q], k2);
      }
    }, ring = (R2, n2) => Array.from({ length: n2 }, (_0, q) => [Math.cos(q / n2 * 6.28318) * R2, Math.sin(q / n2 * 6.28318) * R2]), W = [1, 0.985, 0.96];
    prism(ring(1.12, 80), -0.17, 0.17, W, 0.05);
    prism(ring(1, 80), -0.26, 0.26, [1, 0.1, 0.2], 0.08);
    prism([[-0.3, -0.5], [0.56, 0], [-0.3, 0.5]], 0.2, 0.42, W, 0.06);
    prism([[-0.42, -0.46], [-0.12, -0.46], [-0.12, 0.46], [-0.42, 0.46]], -0.42, -0.2, W, 0.06);
    prism([[0.12, -0.46], [0.42, -0.46], [0.42, 0.46], [0.12, 0.46]], -0.42, -0.2, W, 0.06);
    const g = new Ye();
    g.setAttribute("position", new Pe(new Float32Array(P2), 3));
    g.setAttribute("aN", new Pe(new Float32Array(N2), 3));
    g.setAttribute("aC", new Pe(new Float32Array(C2), 3));
    const m = new tn(g, new en({ transparent: true, uniforms: { ...n, op: { value: 0 } }, vertexShader: `attribute vec3 aN,aC;varying vec3 vN,vC,vP;${Nh}
     void main(){vC=aC;vN=normalMatrix*aN;vec4 mv=modelViewMatrix*vec4(position,1.0);vP=mv.xyz;gl_Position=lens(projectionMatrix*mv);}`, fragmentShader: `${PF}uniform float op,pA,pB;varying vec3 vN,vC,vP;float S(float k){return step(.5,k)*step(k,1.5);}
     void main(){float sw=mix(S(pA),S(pB),prt())*op;if(sw<.01)discard;vec3 q=normalize(vN),l=normalize(vec3(-.4,.75,.6)),v=normalize(-vP);float d=.7+.42*max(dot(q,l),0.0),s=pow(max(dot(q,normalize(l+v)),0.0),42.0);vec3 c=vC*d+s*.55+pow(1.0-max(dot(q,v),0.0),3.0)*.22;gl_FragColor=vec4(c,sw);}` }));
    m.frustumCulled = false;
    m.renderOrder = 4;
    m.visible = false;
    t.add(m);
    return { m, z: -34, n: 0 };
  })();
  function zBtnMove(J, at, an) {
    const on = zCur === 1 || zTg === 1;
    zBtn.m.visible = on;
    if (!on) {
      zBtn.z = -34;
      zBtn.n = 0;
      return;
    }
    zBtn.z += J * 10;
    if (zBtn.z > 5) {
      zBtn.z = -58;
      zBtn.n++;
    }
    const v = { x: 0, y: 0 }, a2 = [2.35, 0.78, -2.4, -0.8][zBtn.n % 4];
    Ti(zBtn.z, at, an, v);
    zWallAt(a2, zBtn.z, zW0);
    zBtn.m.position.set(zW0.x * 0.62 + v.x, zW0.y * 0.62 + v.y + Math.sin(at * 1.1) * 0.18, zBtn.z);
    zBtn.m.rotation.set(Math.sin(at * 0.7) * 0.22, (() => {
      const u = at / 2.1, f2 = u % 1, g = f2 < 0.62 ? 0 : (f2 - 0.62) / 0.38;
      return Math.PI * (Math.floor(u) % 2 + g * g * (3 - 2 * g)) + Math.sin(at * 1.3) * 0.3 - Math.sin(a2 > 1.5 || a2 < -1.5 ? -0.35 : 0.35);
    })(), Math.sin(at * 0.9) * 0.12);
    zBtn.m.scale.setScalar(1.15);
    zBtn.m.material.uniforms.op.value = ro((56 + zBtn.z) / 14);
  }
  const SN = 9, SG = 10.5, zSt = [0, 1].map((q) => Array.from({ length: SN }, (_0, j2) => {
    const m = new tn(new xi(1, 1, 6, 6), new en({ transparent: true, depthWrite: false, side: sn, uniforms: { ...n, sd: { value: q }, tx: { value: null }, op: { value: 0 }, bo: { value: 0 } }, vertexShader: `varying vec2 vU;${Nh}
     void main(){vU=uv;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(position,1.0));}`, fragmentShader: `${PF}uniform float sd,op,bo;uniform sampler2D tx;varying vec2 vU;void main(){float sw=prt();sw=sd>.5?sw:1.0-sw;if(sw<.01)discard;
      float st=floor(uT*7.0);vec2 w=bo*vec2(sin(vU.y*17.0+st*2.3),cos(vU.x*15.0+st*3.1));vec4 c=texture2D(tx,clamp(vU+w,0.0,1.0));gl_FragColor=vec4(c.rgb*(1.0+bo*18.0),sw*c.a*op);}` }));
    m.visible = false;
    m.frustumCulled = false;
    m.renderOrder = -1;
    t.add(m);
    return { m, j: j2, b: 0, k: 0 };
  }));
  const zST = {}, zStTex = (k2) => zST[k2] = zST[k2] || zStick(k2);
  function zStPal(k2, c) {
    const q = c === "A" ? 0 : 1, L1 = STK[k2];
    for (const g of zSt[q]) {
      const L0 = L1 && L1[g.j] ? L1 : 0;
      if (L0 && g.k !== k2) g.b = -6 - g.j * SG;
      if (q === 0 && L0 && zSwap && zSt[1][g.j].k === k2) g.b = zSt[1][g.j].b;
      g.k = L0 ? k2 : 0;
      g.m.visible = !!L0;
      if (L0) {
        const u = g.m.material.uniforms;
        u.tx.value = zStTex(L0[g.j]);
        u.bo.value = k2 === 3 ? 7e-3 : 0;
      }
    }
  }
  function zStickers(J, at, an) {
    const v = { x: 0, y: 0 }, w2 = oi() ? 0.55 : 1;
    for (const q of [0, 1]) for (const g of zSt[q]) {
      if (!g.k) continue;
      g.b += J * (q === 0 && zTg >= 0 && zBz ? Math.max(14, ye * 0.6) : 14 + 5 * te);
      if (g.b > 0) g.b -= SN * SG;
      const e0 = q === 1 ? 1 - zPo : 0, z = zGz(g.b) - e0 * e0 * (zBz ? 60 : 30);
      const u = g.j % 2 ? 1 : -1, x2 = [-3.4, 4.2, -8.2, 8.6, 0.8, -6, 6.2, -9.6, 10][g.j] * w2, y2 = u * [6, 5.6, 4.8, 5.2, 6.8, 6.2, 5.9, 3.8, 4][g.j], c = (3.3 + 1.6 * ve(g.j, 31)) * (oi() ? 0.75 : 1), pop = 1 + 0.05 * Math.sin(at * 2.2 + g.j * 1.7);
      Ti(z, at, an, v);
      zWallAt(Math.atan2(y2, x2), z, zW0);
      g.m.position.set(zW0.x * 0.74 + v.x, zW0.y * 0.74 + v.y + Math.sin(at * 0.8 + g.j) * 0.15, z);
      g.m.scale.set(c * pop * 0.72, c * pop * 0.72, 1);
      g.m.renderOrder = 2 + (z + 80) * 0.01;
      g.m.rotation.set(0, 0, Math.sin(at * 0.5 + g.j * 2) * 0.22);
      g.m.material.uniforms.op.value = ro((e.position.z - z - 0.5) / 1) * ro((46 + z) / 14);
    }
  }
  const zSol = [];
  for (let k2 = 0; k2 < 7; k2++) for (const q of [0, 1]) {
    const f2 = new tn(SOL[1][0].f, sm[q].f), e0 = new ys(SOL[1][0].e, sm[q].l);
    f2.renderOrder = -3;
    e0.renderOrder = -2;
    f2.visible = e0.visible = false;
    f2.frustumCulled = e0.frustumCulled = false;
    t.add(f2);
    t.add(e0);
    zSol.push({ f: f2, e: e0, k: k2, q, b: -6 - k2 * 16, a: 1.1 + k2 * 2.399963, sc: 0.65 + 0.6 * ve(k2, 21), on: 0 });
  }
  function zSolPal(k2, c) {
    const q = c === "A" ? 0 : 1, m = DIM[k2], G2 = SOL[k2];
    sm[q].u.cF.value = zHex(m.f2 || m.f);
    sm[q].u.cS.value = zHex(m.s2 || m.s);
    sm[q].u.cL.value = zHex(m.l);
    for (const o0 of zSol) if (o0.q === q) {
      o0.on = false;
      o0.fc = k2 < 3;
      o0.sp = k2 === 2;
      o0.tl = k2 === 4 ? 0.35 : 0;
      o0.big = [0, 3.9, 4.4, 4.6, 3.6][k2] || 4;
      if (G2) {
        const g = G2[o0.k === 6 ? 0 : o0.k % 3 === 2 ? 1 : 0];
        o0.f.geometry = g.f;
        o0.e.geometry = g.e;
        o0.ln = g.lines;
      }
      if (STK[k2] && o0.k < 6 && o0.k % 3) o0.on = false;
      o0.f.visible = o0.on;
      o0.e.visible = o0.on && o0.ln;
    }
  }
  function zSolids(J, at, an) {
    const sh = n.uSh.value, tw = n.uTw.value, v = { x: 0, y: 0 };
    for (const o0 of zSol) {
      let z;
      if (o0.k < 6) {
        o0.b += ye * J;
        if (o0.b > 0) o0.b -= 96;
        z = zWarp(o0.b);
      } else z = -44;
      if (!o0.on) continue;
      Ti(z, at, an, v);
      let x2 = v.x, y2 = v.y, c = o0.sc;
      if (o0.k < 6) {
        const zc = Math.abs(Math.cos(o0.a)) / (sh[0] * 1.25) + 1e-4, zs = Math.abs(Math.sin(o0.a)) / sh[1] + 1e-4, R2 = 3.15 * Math.pow(Math.pow(zc, sh[2]) + Math.pow(zs, sh[2]), -1 / sh[2]), a0 = o0.a + tw * Math.max(0, -z) * 0.03;
        x2 += Math.cos(a0) * R2;
        y2 += Math.sin(a0) * R2;
      } else c = o0.big || 8;
      for (const g of [o0.f, o0.e]) {
        g.position.set(x2, y2, z);
        g.scale.setScalar(c);
        if (o0.k < 6) g.rotation.set(at * (0.3 + 0.3 * ve(o0.k, 4)) + o0.k, at * (0.4 + 0.3 * ve(o0.k, 6)), o0.k * 2);
        else if (o0.fc) g.rotation.set(Math.PI / 2 + Math.sin(at * 0.5) * 0.22, o0.sp ? at * 0.15 : 0, Math.sin(at * 0.37) * 0.22);
        else g.rotation.set(Math.sin(at * 0.4) * 0.15, at * 0.3, o0.tl || 0);
      }
    }
  }
  const zWarp = (z) => {
    const k2 = ro((z + 9) / 9);
    return z + 60 * Math.pow(k2, 6);
  }, zMul = (z) => 1 + 40 * Math.pow(ro((z + 9) / 9), 5);
  let y = 130, f = new Float32Array(y * 4 * 3), p = new Float32Array(y * 4 * 4), T = new Float32Array(y * 4 * 2), C = [];
  for (let D = 0; D < y; D++) {
    let J = D % 3 !== 0, at = ve(D, 1) * Math.PI * 2, q = -ve(D, 2) * l, St = J ? 3 + ve(D, 3) * 7 : 5 + ve(D, 4) * 12, ct = J ? -(0.45 + ve(D, 5) * 0.4) : 1.5 + ve(D, 6) * 0.8;
    for (let Mt = 0; Mt < 4; Mt++) {
      let It = D * 4 + Mt;
      p.set([at, q, St, ct], It * 4), T.set([Mt >> 1, Mt & 1 ? 1 : -1], It * 2), f.set([0, 0, J ? 1 : 0], It * 3);
    }
    let nt = D * 4;
    C.push(nt, nt + 1, nt + 2, nt + 2, nt + 1, nt + 3);
  }
  let A = new Ye();
  A.setAttribute("position", new Pe(f, 3)), A.setAttribute("aS", new Pe(p, 4)), A.setAttribute("aUV", new Pe(T, 2)), A.setIndex(C);
  let w = new en({ transparent: true, depthWrite: false, side: sn, uniforms: { ...n, uOff: { value: 0 }, uLen: { value: l }, uOn: { value: 0 }, uDark: { value: 0 }, uStretch: { value: 1 } }, vertexShader: `attribute vec4 aS;attribute vec2 aUV;uniform float uOff,uLen,uStretch;varying float vA;varying float vRed;${Nh}
   void main(){float a=aS.x;float len=aS.z*uStretch;float z0=mod(aS.y+uOff*aS.w,uLen)-uLen+4.0;float z=z0+aUV.x*len*(aS.w<0.0?1.0:-1.0);
    vec2 base=vec2(cos(a),sin(a))*${(o * 0.97).toFixed(2)};vec2 tg=vec2(-sin(a),cos(a));vec3 p=vec3(tube(base,z)+tg*aUV.y*.05,z);p.xy+=bend(z);
    vec4 mv=modelViewMatrix*vec4(p,1.0);float d=-mv.z;vRed=position.z;
    float head=aS.w<0.0?1.0-aUV.x:aUV.x;vA=pow(head,1.6)*clamp(d/3.0,0.0,1.0)*clamp(1.0-d/(uLen-8.0),0.0,1.0);gl_Position=lens(projectionMatrix*mv);}`, fragmentShader: `uniform float uOn;${PF}varying float vA;varying float vRed;void main(){float m=prt();
   gl_FragColor=vec4(mix(mix(uInkA,uInkB,m),mix(uHotA,uHotB,m),vRed),vA*uOn*mix(.7,.9,vRed));}` });
  t.add(new tn(A, w));
  let b = [], d = 12, S = 0, N = new Float32Array(d * 6), R = new Ye();
  R.setAttribute("position", new Pe(N, 3));
  let F = new ys(R, new Ji({ color: 13904414, transparent: true, opacity: 0.75 }));
  let G = [[-Math.PI / 2, -1.2], [Math.PI * 0.2, -5.5], [Math.PI * 0.95, -9], [Math.PI * 1.35, -14]];
  for (let D = 0; D < d; D++) {
    let J = mg(D), at = gg(D), q = new en({ transparent: true, depthWrite: false, side: sn, uniforms: { ...n, tA: { value: J }, tB: { value: J }, op: { value: 1 } }, vertexShader: `varying vec2 vU;${Nh}
   void main(){vU=uv;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(position,1.0));}`, fragmentShader: `${PF}uniform sampler2D tA,tB;uniform float op,uHA,uHB;varying vec2 vU;void main(){vec4 c=mix(texture2D(tA,vU),texture2D(tB,vU),prt());gl_FragColor=vec4(c.rgb,c.a*op*mix(uHA,uHB,prt()));}` }), St = new tn(new xi(2.7, 1.58, 8, 6), q);
    J.colorSpace = at.colorSpace = "";
    t.add(St);
    let ct = 0.35 + D * 2.399963, nt = -5 - D * 8;
    b.push({ m: St, L: J, D: at, i: D, b: nt, z: zWarp(nt), a0: ct - nt * S, v: 2.6 + ve(D, 9) * 1.6 });
  }
  let L = new ce(), k = new U(), X = new U(), tt = new U(), V = { x: 0, y: 0 }, et = { x: 0, y: 0 }, Y = { x: 0, y: 0 };
  function it(D, J, at) {
    let q = D.a0, St = o * 0.93, zz = n.uSh.value, zc = Math.abs(Math.cos(q)) / zz[0] + 1e-4, zs = Math.abs(Math.sin(q)) / zz[1] + 1e-4;
    St *= Math.pow(Math.pow(zc, zz[2]) + Math.pow(zs, zz[2]), -1 / zz[2]);
    q += n.uTw.value * Math.max(0, -D.z) * 0.03;
    St *= 1 - 0.2 * zFc();
    Ti(D.z, J, at, V), D.m.position.set(Math.cos(q) * St + V.x, Math.sin(q) * St + V.y, D.z), k.set(-Math.sin(q) * St * S, Math.cos(q) * St * S, -1).normalize().negate(), tt.set(-Math.cos(q), -Math.sin(q), 0), X.crossVectors(tt, k), L.makeBasis(k, X, tt), D.m.quaternion.setFromRotationMatrix(L);
    if (zFc() > 0) {
      Qt.setFromEuler(zEu.set(Math.sin(q) * 0.28, -Math.cos(q) * 0.34, 0));
      D.m.quaternion.slerp(Qt, zFc());
    }
    let z1 = D.z + 1.5 * zTr, z2 = D.z + 4 * zTr, ct = D.i * 6, nt = D.a0 + z1 * S, Mt = D.a0 + z2 * S;
    Ti(z1, J, at, V), Ti(z2, J, at, et), N[ct] = Math.cos(nt) * St + V.x, N[ct + 1] = Math.sin(nt) * St + V.y, N[ct + 2] = z1, N[ct + 3] = Math.cos(Mt) * St + et.x, N[ct + 4] = Math.sin(Mt) * St + et.y, N[ct + 5] = z2;
  }
  let aqV = [], aqF = [];
  {
    const has = new Set(Ol.map(([a2, b2]) => a2 + "," + b2)), ids = {}, em = {};
    const vid = (p2) => {
      const k2 = p2.join();
      if (ids[k2] == null) {
        ids[k2] = aqV.length;
        aqV.push(p2);
      }
      return ids[k2];
    };
    const N2 = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
    const add = (n2, ps) => {
      const f2 = { n: N2[n2], t: n2, v: ps.map(vid), k: [], c: [0, 1, 2].map((i2) => (ps[0][i2] + ps[2][i2]) / 2) };
      f2.v.forEach((a2, i2) => {
        const b2 = f2.v[(i2 + 1) % 4], k2 = Math.min(a2, b2) + "_" + Math.max(a2, b2);
        f2.k.push(k2);
        (em[k2] = em[k2] || []).push(f2);
      });
      aqF.push(f2);
    };
    for (const [a2, b2] of Ol) {
      const l2 = a2 - 2.5, q = a2 - 1.5, t2 = 3 - b2, u = 2 - b2, z = 0.5;
      add(4, [[l2, u, z], [q, u, z], [q, t2, z], [l2, t2, z]]);
      add(5, [[l2, u, -z], [q, u, -z], [q, t2, -z], [l2, t2, -z]]);
      has.has(a2 + 1 + "," + b2) || add(0, [[q, u, z], [q, u, -z], [q, t2, -z], [q, t2, z]]);
      has.has(a2 - 1 + "," + b2) || add(1, [[l2, u, z], [l2, u, -z], [l2, t2, -z], [l2, t2, z]]);
      has.has(a2 + "," + (b2 - 1)) || add(2, [[l2, t2, z], [q, t2, z], [q, t2, -z], [l2, t2, -z]]);
      has.has(a2 + "," + (b2 + 1)) || add(3, [[l2, u, z], [q, u, z], [q, u, -z], [l2, u, -z]]);
    }
    for (const f2 of aqF) {
      f2.e = f2.k.map((k2) => em[k2].filter((g) => g.t === f2.t).length < 2);
      f2.r = f2.v.map((a2, i2) => (3 - Math.max(aqV[a2][1], aqV[f2.v[(i2 + 1) % 4]][1])) / 6);
    }
  }
  let zQs = 0, zPg = 0, zGl = 0, zPr = 0, zTs = 1, zReal = 0, zFlr = 0, zFlt = 0, zMv = 0, zBn = 0, zAm = 0, zJm = 0.016, zRl = 0, zRr = 2, zFade = 0, zSx2 = 0, zSy2 = 0, zSlow = 0.016, zChk = performance.now() + 1500, zBz = 0, zSwap = 0, zOff = 0, zLt = 0, zCe = 0, zPo = 0, zWh = -1e9, zIn = 1, zCur = 5, zTg = -1, zTp = 0, zDur = 1.3, zHome = 0, zHold = 0, zNext = 2, zSz = [1, 1], zCx = 0, zCy = 0, zTx = null, zSv = 0, zAuto = 0, zS = 0, zF = 0, zA = Math.PI / 2, zW = 0, zT = Math.PI / 2, zLa = 0, zAr = 0, zFl = 0, zFd = 0, zTr = 1, zGb = 0, zMx = 0, zMy = 0, zPx = 0, zPy = 0, zGx = 0, zGy = 0, zOx = 0, zOy = 0, zVx = 0, zVy = 0, zSx = -1e4, zSy = 0, zSr = 0, zPu = 1, zC = new U();
  const zHit = (D) => Ot === "idle" && ne < 0.02 && Math.hypot(D.clientX - zSx, D.clientY - zSy) < Math.max(40, zSr * 1.05) && !D.target.closest?.("a,button");
  const zFc = () => 0, zEu = new t.rotation.constructor();
  const zOnF = () => Ee || performance.now() - zWh < 700;
  const zDrop = () => {
    zGb = 0;
    Ee = false;
    Wn.classList.remove("pulling");
  };
  let gt = new Bn();
  t.add(gt);
  let zt = new U(), Q = new U(), mt = innerWidth, vt = innerHeight;
  function wt() {
    mt = innerWidth, vt = innerHeight, _e.setSize(mt, vt, false), Ai.width = Math.round(mt * i), Ai.height = Math.round(vt * i);
    let D = Je(".bar")?.offsetHeight || 58;
    so.style.top = D + "px", so.style.height = `calc(100svh - ${D}px)`;
  }
  wt(), addEventListener("resize", wt);
  let H = { x: 0, y: 0, w: 1, h: 1 }, Lt = (D, J, at) => D + (J - D) * at, ie = Vs ? 0 : 1, Pt = performance.now(), Ot = Vs ? "idle" : "intro", se = 0, Vt = 0, ye = 1, te = 0, Ee = false, re = scrollY, ke = 0, ee = -1, ne = 0, Ie = () => {
    Ot === "intro" && Ve();
  };
  function Ve() {
    Ot === "intro" && (Ot = "land", se = performance.now(), Wn.classList.remove("introing", "paper"), Wn.classList.add("night"));
  }
  Je("#skip").addEventListener("click", Ie), addEventListener("keydown", (D) => {
    Ot === "intro" && (D.key === "Escape" || D.key === " " || D.key === "Enter") && (D.preventDefault(), Ie());
  }), addEventListener("touchstart", (D) => {
    D.target.closest("#skip") || Ie();
  }, { passive: true }), Je("#replay").addEventListener("click", () => {
    Ot === "idle" && ne <= 0 && (Ot = "intro", Pt = performance.now(), ie = 1, zFl = zLa = zCe = zAr = zS = zSv = 0, zIn = 1, zHome = 0, zSet(5), zDrop(), Wn.classList.add("introing"));
  });
  let P = (D) => D.clientX >= H.x && D.clientX <= H.x + H.w && D.clientY >= H.y && D.clientY <= H.y + H.h;
  addEventListener("pointerdown", (D) => {
    if (Ot !== "idle" || D.button > 0 || !P(D) || D.target.closest("a,button")) return;
    zPx = D.clientX;
    zPy = D.clientY;
    zGb = zHit(D) ? 1 : 0;
    Ee = true;
    try {
      Wn.setPointerCapture(D.pointerId);
    } catch {
    }
    Wn.classList.add("pulling");
  }), addEventListener("pointerup", () => {
    Ee = false;
    zDrop();
  }), addEventListener("pointercancel", () => {
    Ee = false;
    zDrop();
  }), addEventListener("blur", () => {
    Ee = false;
    zDrop();
  }), addEventListener("touchstart", (D) => {
    zGb && D.cancelable && D.preventDefault();
  }, { passive: false }), addEventListener("touchmove", (D) => {
    Ee && (zGb || te > 0.3) && D.cancelable && D.preventDefault();
  }, { passive: false }), addEventListener("pointermove", (D) => {
    zMv = 1;
    zPx = D.clientX;
    zPy = D.clientY;
    if (D.pointerType === "mouse" || zGb) {
      zMx = zPx / mt * 2 - 1;
      zMy = zPy / vt * 2 - 1;
    }
    Wn.classList.toggle("near", !Ee && D.pointerType === "mouse" && zHit(D));
  }), !Vs && scrollY < 10 && !location.hash ? Wn.classList.add("introing") : (Ot = "idle", ie = 0, zFl = zFd = 1, zIn = 0, Wn.classList.remove("introing")), window.__t5 = () => ({ v: te, ang: zA, dim: zCur, to: zTg, tp: zTp, phase: Ot, P: ne, dark: ee });
  let De = new Qe(), Qt = new Qe(), oe = new U(0, 0, 1), dt = new U(0, -1, 0), he = new U(), Rt = new U(), Ut = new U(), M = new U(), x = new U(), O = new U(), st = new U(), j = new U(), lt = new U(), ht = performance.now(), $ = true, K = 0;
  document.addEventListener("visibilitychange", () => {
    $ = !document.hidden, ht = performance.now();
  });
  function ut(D, J, at, q, St) {
    if (at <= 0.01) return;
    let ct = oi() ? 50 : 80, nt = Math.hypot(H.w, H.h) * 0.8 * i;
    Ht.fillStyle = St;
    let Mt = Math.floor(q * 12);
    for (let It = 0; It < ct; It++) {
      if (ve(It, Mt) > 0.3 + at * 0.65) continue;
      let kt = It / ct * Math.PI * 2 + ve(It, Mt + 3) * 0.07, we = nt * (0.42 + 0.3 * ve(It + 5, Mt) - 0.2 * at), Se = 2e-3 + 7e-3 * ve(It, Mt + 7);
      Ht.beginPath(), Ht.moveTo(D + Math.cos(kt - Se) * nt, J + Math.sin(kt - Se) * nt), Ht.lineTo(D + Math.cos(kt) * we, J + Math.sin(kt) * we), Ht.lineTo(D + Math.cos(kt + Se) * nt, J + Math.sin(kt + Se) * nt), Ht.fill();
    }
  }
  function zRush(D, J, f2, q) {
    if (f2 <= 0) return;
    const R2 = Math.hypot(H.w, H.h) * 1.1 * i, n2 = oi() ? 90 : 140, fr = Math.floor(q * 24), g = f2 * f2;
    Ht.fillStyle = "#0B0B0C";
    for (let a2 = 0; a2 < n2; a2++) {
      const an = (a2 + ve(a2, 3) * 0.9) / n2 * Math.PI * 2, r0 = R2 * Math.pow(1 - f2, 1.3) * (0.35 + 0.65 * ve(a2, fr)), w2 = 4e-3 + 0.075 * g * (0.45 + 0.55 * ve(a2, fr + 9)), c = Math.cos, s2 = Math.sin;
      Ht.beginPath();
      Ht.moveTo(D + c(an - w2) * R2, J + s2(an - w2) * R2);
      Ht.lineTo(D + c(an) * r0, J + s2(an) * r0);
      Ht.lineTo(D + c(an + w2) * R2, J + s2(an + w2) * R2);
      Ht.fill();
    }
    const v = Ht.createRadialGradient(D, J, R2 * 0.75 * (1 - f2), D, J, R2 * (1.02 - 0.9 * f2));
    v.addColorStop(0, "rgba(11,11,12,0)");
    v.addColorStop(1, `rgba(11,11,12,${Math.min(1, g * 1.3)})`);
    Ht.fillStyle = v;
    Ht.fillRect(H.x * i, H.y * i, H.w * i, H.h * i);
    if (f2 > 0.9) {
      Ht.fillStyle = `rgba(11,11,12,${(f2 - 0.9) * 10})`;
      Ht.fillRect(H.x * i, H.y * i, H.w * i, H.h * i);
    }
  }
  function bt(D, J, at, q) {
    if (at <= 0) return;
    let St = Math.hypot(H.w, H.h) * 1.05 * i, ct = at * at * (3 - 2 * at), nt = St * ct;
    Ht.fillStyle = "#0B0B0C", Ht.beginPath();
    let Mt = 140;
    for (let It = 0; It <= Mt; It++) {
      let kt = It / Mt * Math.PI * 2, Se = ve(It % Mt, 7) > 0.8 ? (0.2 + 0.35 * ve(It % Mt, 9)) * (1 - ct * 0.7) : 0, Re = nt * (1 + 0.08 * Math.sin(kt * 5 + q * 2) + 0.05 * Math.sin(kt * 13 - q) + Se);
      It ? Ht.lineTo(D + Math.cos(kt) * Re, J + Math.sin(kt) * Re) : Ht.moveTo(D + Math.cos(kt) * Re, J + Math.sin(kt) * Re);
    }
    Ht.closePath(), Ht.fill();
    for (let It = 0; It < 26; It++) {
      let kt = ve(It, 11) * 6.283, we = nt * (1.08 + 0.5 * ve(It, 12)) * (0.6 + 0.4 * ct), Se = (2 + 7 * ve(It, 13)) * i * (1 - ct * 0.5);
      Ht.beginPath(), Ht.arc(D + Math.cos(kt) * we, J + Math.sin(kt) * we, Se, 0, 6.283), Ht.fill();
    }
  }
  const zMixC = (a2, b2, t2) => {
    const x2 = zHex(a2), y2 = zHex(b2);
    return `rgb(${x2.map((v, k2) => Math.round(255 * (v + (y2[k2] - v) * t2))).join()})`;
  }, zPalAt = (P2, t2) => {
    const x2 = ro(t2) * (P2.length - 1), k2 = Math.min(P2.length - 2, Math.floor(x2));
    return zMixC(P2[k2], P2[k2 + 1], x2 - k2);
  };
  const zSwt = { "2,0": ["#FF9FB2", "#F47F97", "#DE657E", "#9C3F53"], "2,1": ["#FFC02E", "#EDA812", "#D18F06", "#8F6000"], "2,2": ["#2FA36B", "#228956", "#197347", "#0D4A2C"], "2,3": ["#FFF1D6", "#EEDCB8", "#D8C49C", "#9C8862"], "2,4": ["#FF6B3D", "#EA5528", "#CC4218", "#86270A"], "2,5": ["#E60023", "#C4001E", "#A00018", "#6B0010"], "0,3": ["#4FB3E8", "#369CD2", "#2585B9", "#14567A"], "4,3": ["#FF9FB2", "#F47F97", "#DE657E", "#9C3F53"], "1,4": ["#FFC02E", "#EDA812", "#D18F06", "#8F6000"], "3,4": ["#1F7F86", "#156A70", "#0E575C", "#06363A"] };
  function zFill(st2, f2, face, side) {
    const yy = (3 - f2.c[1]) / 6, front = f2.t > 3;
    if (st2 === 1) return front ? zPalAt(["#FF6A78", "#F5203B", "#C90D2A"], yy) : f2.t === 2 ? "#FFA3AC" : f2.t === 3 ? "#7E0719" : "#A30C22";
    if (st2 === 2) return front ? "#FFFDF8" : f2.t === 2 ? "#EFE9DF" : f2.t === 3 ? "#A79F94" : "#CFC7BB";
    if (st2 === 3) return front ? "#0A0714" : "#120B26";
    if (st2 === 1.5) return "#6d5a45";
    if (st2 === 5) {
      const c = zSwt[Math.round(f2.c[0] - f2.n[0] * 0.5 + 2) + "," + Math.round(2.5 - f2.c[1] + f2.n[1] * 0.5)] || zSwt["2,5"];
      return c[front ? 0 : f2.t === 2 ? 1 : f2.t === 3 ? 3 : 2];
    }
    if (st2 === 4) {
      const ca = Math.round(f2.c[0] + 2), cb = Math.round(2.5 - f2.c[1]), h = ca === 0 || ca === 4 || cb === 5, b0 = cb === 0;
      return front ? h ? "#FFF200" : b0 ? "#6C5BFF" : "#FF3D96" : f2.t === 2 ? h ? "#FFFBA0" : b0 ? "#B0A6FF" : "#FF9CCB" : h ? "#C9A800" : b0 ? "#3A2BC0" : "#A3155C";
    }
    return front ? face : st2 > 5 && f2.t === 2 ? DIM[st2].tp : side;
  }
  const zNeon = ["#FF2FD0", "#B04CFF", "#25B7FF", "#27F07A"];
  const zHeart = (x2, y2, z, rot, c) => {
    Ht.save();
    Ht.translate(x2, y2);
    Ht.rotate(rot);
    Ht.fillStyle = c;
    Ht.beginPath();
    Ht.moveTo(0, z * 0.9);
    Ht.bezierCurveTo(-z * 1.5, -z * 0.1, -z * 0.8, -z * 1.15, 0, -z * 0.35);
    Ht.bezierCurveTo(z * 0.8, -z * 1.15, z * 1.5, -z * 0.1, 0, z * 0.9);
    Ht.fill();
    Ht.restore();
  };
  function zTrail(st2, D) {
    const tm = K / 8, p2 = zt.set(0, 2.9, 0).applyMatrix4(gt.matrixWorld).project(e);
    if (p2.z > 1) return;
    const x0 = (H.x + (p2.x + 1) / 2 * H.w) * i, y0 = (H.y + (1 - p2.y) / 2 * H.h) * i, qx = x0 - zCx, qy = y0 - zCy, ql = Math.max(1, Math.hypot(qx, qy)), ux = qx / ql, uy = qy / ql, U2 = zSr * i, N2 = st2 === 2 ? 8 : 9;
    for (let k2 = 0; k2 < N2; k2++) {
      const ph = (tm * (st2 === 2 ? 0.85 : 0.6) + k2 / N2) % 1, h = ve(k2, st2), sw = Math.sin(tm * (st2 === 2 ? 5 : 2.6) + k2 * 2.1) * U2 * (st2 === 2 ? 0.12 : 0.26) * ph, ds = U2 * (0.15 + 1.9 * ph), x2 = x0 + ux * ds - uy * (sw + (h - 0.5) * U2 * 0.5 * ph), y2 = y0 + uy * ds + ux * (sw + (h - 0.5) * U2 * 0.5 * ph), z = U2 * (0.09 + 0.07 * h) * Math.sin(Math.PI * Math.min(1, ph * 1.15 + 0.08));
      if (z <= 0) continue;
      Ht.globalAlpha = D * (1 - ph * ph);
      if (st2 === 2) zHeart(x2, y2, z * 1.15, Math.sin(tm * 4 + k2) * 0.35, ["#FF2E63", "#FFFFFF", "#FFC45C"][k2 % 3]);
      else if (st2 === 5) {
        if (k2 % 3 === 0) zHeart(x2, y2, z * 1.1, tm * 1.5 + k2, "#E8385C");
        else {
          Ht.save();
          Ht.translate(x2, y2);
          Ht.rotate(tm * 2.2 + k2);
          Ht.scale(1, 0.35 + 0.65 * Math.abs(Math.sin(tm * 3 + k2)));
          Ht.fillStyle = k2 % 3 === 1 ? "#FFB3C1" : "#7CBD89";
          Ht.beginPath();
          Ht.ellipse(0, 0, z * 1.35, z * 0.7, 0, 0, 6.3);
          Ht.fill();
          Ht.restore();
        }
      } else {
        Ht.globalAlpha = D * (ph > 0.85 ? (1 - ph) / 0.15 : 1);
        Ht.strokeStyle = "#0B0716";
        Ht.lineWidth = z * 0.3;
        Ht.fillStyle = ["#FFF200", "#FF3D96", "#8A80FF"][k2 % 3];
        Ht.beginPath();
        if (k2 % 3 === 1) Ht.arc(x2, y2, z * 0.8, 0, 6.3);
        else for (let q = 0; q < 10; q++) {
          const b0 = q * Math.PI / 5 + tm * 2 + k2, R2 = q % 2 ? z * 0.62 : z * 1.4;
          q ? Ht.lineTo(x2 + Math.sin(b0) * R2, y2 - Math.cos(b0) * R2) : Ht.moveTo(x2 + Math.sin(b0) * R2, y2 - Math.cos(b0) * R2);
        }
        Ht.closePath();
        Ht.stroke();
        Ht.fill();
      }
    }
    Ht.globalAlpha = 1;
  }
  function zFace(st2, ca, cb, Q2, sz, al) {
    const tm = K / 8, poly = (cu, cv, ru, rv2, c, a0 = 0, a1 = 6.2832) => {
      Ht.fillStyle = c;
      Ht.beginPath();
      for (let k2 = 0; k2 <= 20; k2++) {
        const a2 = a0 + (a1 - a0) * k2 / 20, z = Q2(cu + Math.cos(a2) * ru, cv + Math.sin(a2) * rv2);
        k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
      }
      Ht.fill();
    }, arc = (cu, cv, ru, rv2, a0, a1, c, w2, dash) => {
      Ht.strokeStyle = c;
      Ht.lineWidth = sz * w2;
      if (dash) Ht.setLineDash([sz * 0.1, sz * 0.12]);
      Ht.beginPath();
      for (let k2 = 0; k2 <= 14; k2++) {
        const a2 = a0 + (a1 - a0) * k2 / 14, z = Q2(cu + Math.cos(a2) * ru, cv + Math.sin(a2) * rv2);
        k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
      }
      Ht.stroke();
      Ht.setLineDash([]);
    };
    Ht.globalAlpha = al;
    const left = ca === 1, eye = cb === 4 && (ca === 1 || ca === 3), look = Math.max(-1, Math.min(1, zW * 0.45)) * 0.09, bl = (tm + (left ? 0 : 0.03)) % 3.4 < 0.13;
    if (st2 === 2) {
      if (eye) {
        poly(0.5, 0.47, 0.43, 0.45, "#fff");
        const sp = (left ? 1 : -1) * tm * 5.5;
        Ht.strokeStyle = "#3B1690";
        Ht.lineWidth = sz * 0.075;
        Ht.beginPath();
        for (let k2 = 0; k2 <= 34; k2++) {
          const q = k2 / 34, a2 = q * 13 + sp, z = Q2(0.5 + Math.cos(a2) * 0.37 * q, 0.47 + Math.sin(a2) * 0.39 * q);
          k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
        }
        Ht.stroke();
        const lid = bl ? 0.98 : 0.36 + 0.1 * Math.sin(tm * 1.3);
        Ht.fillStyle = "#8E2A9E";
        Ht.beginPath();
        [[0, 1], [1, 1], [1, 1 - lid * 0.9], [0.5, 1 - lid], [0, 1 - lid * 0.9]].forEach(([u, v], k2) => {
          const z = Q2(u, v);
          k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
        });
        Ht.fill();
        arc(0.5, 0.17, 0.34, 0.13, Math.PI * 1.1, Math.PI * 1.9, "#7A1F8C", 0.07);
        return 1;
      }
      if (ca === 2 && cb === 4) {
        const op = 0.3 + 0.05 * Math.sin(tm * 1.6);
        poly(0.5, 0.42, 0.2, op, "#2A1038");
        poly(0.5, 0.28, 0.12, op * 0.4, "#FF6B8E");
        return 1;
      }
      if ((ca === 0 || ca === 4) && cb === 3) {
        {
          const fk = 0.75 + 0.25 * Math.sin(tm * 13 + ca) * Math.sin(tm * 7);
          Ht.fillStyle = "#0E0D13";
          Ht.beginPath();
          [[0.2, 0.04], [0.8, 0.04], [0.8, 0.96], [0.2, 0.96]].forEach(([u, v], k2) => {
            const z = Q2(u, v);
            k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
          });
          Ht.fill();
          Ht.globalAlpha = al * fk;
          Ht.fillStyle = "#BFE3FF";
          Ht.beginPath();
          [[0.27, 0.12], [0.73, 0.12], [0.73, 0.88], [0.27, 0.88]].forEach(([u, v], k2) => {
            const z = Q2(u, v);
            k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
          });
          Ht.fill();
          Ht.globalAlpha = al;
          const c = Q2(0.5, 0.18 + (tm * 0.9 + ca * 0.3) % 1 * 0.6);
          zHeart(c[0], c[1], sz * 0.13, 0, "#FF2E63");
        }
        return 1;
      }
      return 0;
    }
    if (st2 === 5) {
      if (eye) {
        if (bl) arc(0.5, 0.52, 0.25, 0.12, Math.PI, Math.PI * 2, "#7A1C2C", 0.09);
        else {
          poly(0.5, 0.5, 0.35, 0.35, "#7A1C2C");
          poly(0.5, 0.5, 0.29, 0.29, "#E8385C");
          arc(0.5, 0.5, 0.21, 0.21, 0, 6.2832, "#FFC2CF", 0.04);
          for (const [u, v] of [[-0.075, -0.075], [0.075, 0.075], [-0.075, 0.075], [0.075, -0.075]]) poly(0.5 + u + look * 0.5, 0.5 + v, 0.035, 0.035, "#5A0F1E");
        }
        arc(left ? 0.2 : 0.8, 0.93, 0.12, 0.06, Math.PI * 1.05, Math.PI * 1.9, "#7A1C2C", 0.05);
        return 1;
      }
      if (ca === 2 && cb === 4) {
        arc(0.5, 0.66, 0.3, 0.32, Math.PI * 1.12, Math.PI * 1.88, "#7A1C2C", 0.085, 1);
        poly(0.13, 0.62, 0.1, 0.085, "#FF8FA3");
        poly(0.87, 0.62, 0.1, 0.085, "#FF8FA3");
        return 1;
      }
      if ((ca === 0 || ca === 4) && cb === 3) {
        const c = Q2(0.5, 0.5);
        zHeart(c[0], c[1], sz * 0.3, 0, "#E8385C");
        Ht.setLineDash([sz * 0.07, sz * 0.07]);
        Ht.strokeStyle = "#fff";
        Ht.lineWidth = sz * 0.035;
        Ht.beginPath();
        Ht.arc(c[0], c[1], sz * 0.4, 0, 6.3);
        Ht.stroke();
        Ht.setLineDash([]);
        return 1;
      }
      return 0;
    }
    const N2 = "#0B0716", pg0 = (P2, c) => {
      Ht.fillStyle = c;
      Ht.beginPath();
      P2.forEach(([u, v], k2) => {
        const z = Q2(u, v);
        k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
      });
      Ht.fill();
    }, m0 = (P2) => left ? P2 : P2.map(([u, v]) => [1 - u, v]);
    if (eye) {
      pg0([[0, 0], [1, 0], [1, 1], [0, 1]], N2);
      const q = bl ? 0.04 : 1, sq = Math.sin(tm * 0.9) > 0.75 ? 0.55 : 1, lk = look * 0.9;
      pg0(m0([[0.08, 0.5 + 0.42 * q], [0.92, 0.5 + 0.14 * q], [0.86, 0.5 - 0.27 * q * sq], [0.34, 0.5 - 0.34 * q * sq]]).map(([u, v]) => [u + lk, v]), "#fff");
      return 1;
    }
    if (ca === 2 && cb === 4) {
      pg0([[0, 1], [0.5, 0.8], [1, 1], [1, 0], [0.5, 0.22], [0, 0]], N2);
      return 1;
    }
    if (ca === 2 && cb === 5) {
      const g = 0.06 * Math.sin(tm * 2.2);
      pg0([[0.1, 0.68], [0.94, 0.8 + g], [0.84, 0.42], [0.55, 0.22], [0.26, 0.36]], N2);
      pg0([[0.2, 0.63], [0.84, 0.72 + g], [0.79, 0.54], [0.24, 0.47]], "#fff");
      return 1;
    }
    if (ca === 2 && cb === 2) {
      const c = Q2(0.5, 0.5);
      poly(0.5, 0.5, 0.42, 0.42, N2);
      poly(0.5, 0.5, 0.35, 0.35, "#FFE800");
      Ht.fillStyle = "#FF1F3D";
      Ht.beginPath();
      for (let k2 = 0; k2 < 10; k2++) {
        const a2 = k2 * Math.PI / 5, R2 = k2 % 2 ? 0.12 : 0.29, z = Q2(0.5 + Math.sin(a2) * R2, 0.5 + Math.cos(a2) * R2);
        k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
      }
      Ht.fill();
      return 1;
    }
    if ((ca === 0 || ca === 4) && cb === 3) {
      pg0([[0.62, 0.92], [0.22, 0.44], [0.46, 0.46], [0.36, 0.08], [0.78, 0.6], [0.53, 0.57]], N2);
      return 1;
    }
    return 0;
  }
  function zKit(st2, D, pt) {
    const tm = K / 8, U2 = zSr * i, pj = (x2, y2, z) => {
      zt.set(x2, y2, z).applyMatrix4(gt.matrixWorld).project(e);
      return [(H.x + (zt.x + 1) / 2 * H.w) * i, (H.y + (1 - zt.y) / 2 * H.h) * i, zt.z];
    }, T0 = pj(0, 2.9, 0);
    if (T0[2] > 1) return;
    const qx = T0[0] - zCx, qy = T0[1] - zCy, ql = Math.max(1, Math.hypot(qx, qy)), ux = qx / ql, uy = qy / ql;
    Ht.save();
    for (let k2 = 0; k2 < 4; k2++) {
      const ph = (tm * (st2 === 8 ? 0.8 : 0.55) + k2 / 4) % 1, ds = U2 * (0.12 + 1.5 * ph), sw = Math.sin(tm * 2 + k2 * 2.3) * U2 * 0.16 * ph + (k2 - 1.5) * U2 * 0.13 * ph, x2 = T0[0] + ux * ds - uy * sw, y2 = T0[1] + uy * ds + ux * sw, z = U2 * 0.19 * Math.sin(Math.PI * Math.min(1, ph * 1.1 + 0.1));
      if (z <= 1) continue;
      Ht.globalAlpha = D * (1 - ph * ph);
      if (st2 === 6) {
        if (k2 % 2) zHeart(x2, y2, z, 0.2 * Math.sin(tm * 2 + k2), "#FF62CE");
        else {
          Ht.fillStyle = "#fff";
          Ht.beginPath();
          for (let q = 0; q < 8; q++) {
            const a2 = q * Math.PI / 4 + tm * 0.4, R2 = q % 2 ? z * 0.36 : z * 1.15;
            q ? Ht.lineTo(x2 + Math.sin(a2) * R2, y2 - Math.cos(a2) * R2) : Ht.moveTo(x2 + Math.sin(a2) * R2, y2 - Math.cos(a2) * R2);
          }
          Ht.fill();
        }
      } else if (st2 === 13) {
        Ht.fillStyle = k2 % 2 ? "#25F4EE" : "#FE2C55";
        Ht.beginPath();
        Ht.ellipse(x2 - z * 0.3, y2 + z * 0.7, z * 0.5, z * 0.38, -0.3, 0, 7);
        Ht.fill();
        Ht.fillRect(x2 + z * 0.02, y2 - z * 0.9, z * 0.2, z * 1.6);
        Ht.fillRect(x2 + z * 0.02, y2 - z * 0.9, z * 0.8, z * 0.32);
      } else if (st2 === 14) {
        Ht.fillStyle = "#fff";
        for (let u = 0; u < 5; u++) {
          const h = z * (0.4 + 1.3 * Math.abs(Math.sin(tm * 9 + u * 1.7 + k2)));
          Ht.fillRect(x2 + (u - 2.5) * z * 0.42, y2 - h / 2, z * 0.24, h);
        }
      } else if (st2 === 16) {
        Ht.fillStyle = "#fff";
        Ht.beginPath();
        Ht.moveTo(x2 - z * 0.6, y2 - z * 0.8);
        Ht.lineTo(x2 + z * 0.9, y2);
        Ht.lineTo(x2 - z * 0.6, y2 + z * 0.8);
        Ht.fill();
      } else if (st2 === 7) {
        Ht.fillStyle = "#fff";
        Ht.strokeStyle = "#3A0F00";
        Ht.lineWidth = z * 0.42;
        Ht.lineJoin = "round";
        Ht.textAlign = "center";
        Ht.textBaseline = "middle";
        Ht.font = "italic 900 " + z * 2.3 + "px Archivo,sans-serif";
        Ht.strokeText("+1", x2, y2);
        Ht.fillText("+1", x2, y2);
      } else {
        const w2 = z * (2.1 + 1.5 * ve(k2, Math.floor(tm * 0.8 + k2 / 4)));
        Ht.fillStyle = "#18181B";
        Ht.beginPath();
        Ht.roundRect(x2 - w2 / 2 - z * 0.5, y2 - z * 0.6, w2 + z, z * 1.2, z * 0.45);
        Ht.fill();
        Ht.fillStyle = ["#00F593", "#BF94FF", "#FF7AB8", "#6FC7FF"][k2];
        Ht.beginPath();
        Ht.arc(x2 - w2 / 2, y2, z * 0.26, 0, 7);
        Ht.fill();
        Ht.fillStyle = "#EFEFF1";
        Ht.beginPath();
        Ht.roundRect(x2 - w2 / 2 + z * 0.5, y2 - z * 0.14, w2 - z * 0.5, z * 0.28, z * 0.14);
        Ht.fill();
      }
    }
    Ht.globalAlpha = D;
    Ht.lineCap = Ht.lineJoin = "round";
    if (st2 === 6) {
      const a2 = tm * 0.7, x2 = T0[0] + Math.cos(a2) * U2 * 0.34, y2 = T0[1] + Math.sin(a2) * U2 * 0.2 - U2 * 0.1, z = U2 * 0.13;
      Ht.fillStyle = "#FFE9A8";
      Ht.strokeStyle = "#001935";
      Ht.lineWidth = z * 0.3;
      Ht.beginPath();
      Ht.arc(x2, y2, z, 0.6, 5.1);
      Ht.arc(x2 + z * 0.55, y2 - z * 0.18, z * 0.78, 4.75, 0.95, true);
      Ht.closePath();
      Ht.stroke();
      Ht.fill();
    } else if (st2 === 8) {
      const L2 = [];
      for (let k2 = 0; k2 <= 14; k2++) {
        const a2 = Math.PI * k2 / 14, p2 = pj(-Math.cos(a2) * 2, -0.35 + Math.sin(a2) * 1.75, -0.1);
        if (p2[2] > 1) {
          Ht.restore();
          return;
        }
        L2.push(p2);
      }
      for (const [c, w2] of [["#fff", 0.15], ["#0E0E10", 0.1], ["#9146FF", 0.035]]) {
        Ht.strokeStyle = c;
        Ht.lineWidth = U2 * w2;
        Ht.beginPath();
        L2.forEach((p2, k2) => k2 ? Ht.lineTo(p2[0], p2[1]) : Ht.moveTo(p2[0], p2[1]));
        Ht.stroke();
      }
    }
    Ht.restore();
  }
  function zFlow(D, [c1, c2]) {
    const tm = K / 8, p2 = zt.set(0, 2.7, 0).applyMatrix4(gt.matrixWorld).project(e);
    if (p2.z > 1) return;
    const x0 = (H.x + (p2.x + 1) / 2 * H.w) * i, y0 = (H.y + (1 - p2.y) / 2 * H.h) * i, qx = x0 - zCx, qy = y0 - zCy, ql = Math.max(1, Math.hypot(qx, qy)), ux = qx / ql, uy = qy / ql, U2 = zSr * i, N2 = 26;
    const at0 = (s2, o2) => {
      const m = U2 * 0.42 * Math.pow(s2, 0.7), v = Math.sin(s2 * 7 - tm * 9) * m + Math.sin(s2 * 13 - tm * 14) * m * 0.3 - zW * U2 * 0.12 * s2 * s2, d2 = U2 * 3.6 * s2;
      return [x0 + ux * d2 - uy * (v + o2), y0 + uy * d2 + ux * (v + o2)];
    }, rib = (o2, w2, a2, b2, c) => {
      Ht.fillStyle = c;
      Ht.beginPath();
      for (let k2 = 0; k2 <= N2; k2++) {
        const s2 = a2 + (b2 - a2) * k2 / N2, z = at0(s2, U2 * (o2 * s2 + w2 * Math.sin(Math.PI * Math.min(1, k2 / N2 * 1.02)) * (0.7 + 0.3 * Math.sin(s2 * 17 - tm * 16))));
        k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
      }
      for (let k2 = N2; k2 >= 0; k2--) {
        const s2 = a2 + (b2 - a2) * k2 / N2, z = at0(s2, U2 * (o2 * s2 - w2 * Math.sin(Math.PI * Math.min(1, k2 / N2 * 1.02)) * (0.7 + 0.3 * Math.sin(s2 * 11 - tm * 12 + 2))));
        Ht.lineTo(z[0], z[1]);
      }
      Ht.fill();
    };
    Ht.save();
    Ht.globalAlpha = D;
    rib(0.05, 0.3, 0, 1, c1);
    rib(-0.42, 0.13, 0.12, 0.86, c1);
    rib(0.5, 0.1, 0.2, 1, c2);
    rib(0.16, 0.085, 0.06, 0.92, c2);
    rib(-0.12, 0.035, 0.1, 0.7, c2);
    for (let k2 = 0; k2 < 9; k2++) {
      const ph = (tm * 1.1 + k2 / 9) % 1, z = at0(ph, U2 * (ve(k2, 7) - 0.5) * 1.9 * ph);
      Ht.fillStyle = k2 % 3 ? c1 : c2;
      Ht.beginPath();
      Ht.ellipse(z[0], z[1], U2 * 0.09 * (1 - ph * 0.5), U2 * 0.045, Math.atan2(uy, ux), 0, 6.3);
      Ht.fill();
    }
    Ht.restore();
  }
  function zCape(D) {
    const tm = K / 8, pj = (x2, y2, z) => {
      zt.set(x2, y2, z).applyMatrix4(gt.matrixWorld).project(e);
      return [(H.x + (zt.x + 1) / 2 * H.w) * i, (H.y + (1 - zt.y) / 2 * H.h) * i, zt.z];
    }, R2 = 12, C0 = 8, g = [];
    for (let r0 = 0; r0 <= R2; r0++) {
      const v = r0 / R2, row = [];
      for (let c = 0; c <= C0; c++) {
        const u = c / C0 * 2 - 1, fl = v * v;
        row.push(pj(u * (1 + 1.15 * Math.pow(v, 0.8)) + fl * 0.34 * Math.sin(tm * 7 - v * 5) - zW * 0.16 * fl, -1.1 + 4.9 * v + (r0 === R2 ? c % 2 ? 0 : 0.42 : 0) + fl * 0.12 * Math.sin(tm * 9 + u * 5), -0.62 - 0.5 * fl + fl * 0.28 * Math.sin(tm * 8.5 - v * 6 + u * 4)));
      }
      g.push(row);
    }
    if (g.some((q) => q.some((p2) => p2[2] > 1))) return;
    const ol = [...g.map((q) => q[0]), ...g[R2].slice(1), ...g.map((q) => q[C0]).reverse().slice(1)], path = () => {
      Ht.beginPath();
      ol.forEach((p2, k2) => k2 ? Ht.lineTo(p2[0], p2[1]) : Ht.moveTo(p2[0], p2[1]));
      Ht.closePath();
    }, U2 = zSr * i;
    Ht.save();
    Ht.globalAlpha = D;
    path();
    Ht.lineWidth = U2 * 0.13;
    Ht.strokeStyle = "#fff";
    Ht.stroke();
    Ht.lineWidth = U2 * 0.055;
    Ht.strokeStyle = "#1B0616";
    Ht.stroke();
    Ht.fillStyle = "#00C878";
    Ht.fill();
    path();
    Ht.clip();
    Ht.fillStyle = "#D4FF3A";
    for (let r0 = 5; r0 < R2; r0++) for (let c = 0; c < C0; c++) {
      const p2 = g[r0][c], q = g[r0 + 1][c + 1], m = U2 * 0.052 * (r0 - 4) / (R2 - 4);
      Ht.beginPath();
      Ht.arc((p2[0] + q[0]) / 2, (p2[1] + q[1]) / 2, m, 0, 6.3);
      Ht.fill();
    }
    Ht.strokeStyle = "#1B0616";
    Ht.lineWidth = U2 * 0.03;
    for (const c of [2, 4, 6]) {
      Ht.beginPath();
      for (let r0 = 3; r0 <= R2; r0++) {
        const p2 = g[r0][c];
        r0 > 3 ? Ht.lineTo(p2[0], p2[1]) : Ht.moveTo(p2[0], p2[1]);
      }
      Ht.stroke();
    }
    Ht.restore();
  }
  function zHat(st2, pt) {
    const cs = [0, 1, 2, 3].map((k2) => {
      const q = [[-0.5, 2.55, 0.5], [0.5, 2.55, 0.5], [0.5, 2.55, -0.5], [-0.5, 2.55, -0.5]][k2];
      zt.set(...q).applyMatrix4(gt.matrixWorld).project(e);
      return [(H.x + (zt.x + 1) / 2 * H.w) * i, (H.y + (1 - zt.y) / 2 * H.h) * i, zt.z];
    });
    if (cs.some((c) => c[2] > 1)) return;
    const cx = (cs[0][0] + cs[1][0]) / 2, cy = (cs[0][1] + cs[1][1]) / 2, dx2 = cs[1][0] - cs[0][0], dy = cs[1][1] - cs[0][1], z = Math.hypot(dx2, dy), tm = K / 8;
    if (z < 6 * i) return;
    Ht.save();
    Ht.translate(cx, cy);
    Ht.rotate(Math.atan2(dy, dx2) + Math.sin(tm * 3.4) * 0.07);
    if (st2 === 5) {
      const fl = 1 + 0.07 * Math.sin(tm * 7);
      Ht.lineWidth = z * 0.07;
      Ht.strokeStyle = "#fff";
      for (const sg of [-1, 1]) {
        Ht.fillStyle = "#E8385C";
        Ht.beginPath();
        Ht.moveTo(0, 0);
        Ht.bezierCurveTo(sg * z * 0.5, -z * 0.75 * fl, sg * z * 1.15 * fl, -z * 0.55, sg * z * 1.02 * fl, 0);
        Ht.bezierCurveTo(sg * z * 1.15 * fl, z * 0.5, sg * z * 0.5, z * 0.6 * fl, 0, 0);
        Ht.stroke();
        Ht.fill();
        Ht.fillStyle = "#B8152F";
        Ht.beginPath();
        Ht.moveTo(sg * z * 0.12, 0);
        Ht.quadraticCurveTo(sg * z * 0.5, -z * 0.26, sg * z * 0.74, -z * 0.1);
        Ht.quadraticCurveTo(sg * z * 0.5, z * 0.1, sg * z * 0.12, 0);
        Ht.fill();
      }
      Ht.fillStyle = "#FF6B84";
      Ht.beginPath();
      Ht.roundRect(-z * 0.2, -z * 0.22, z * 0.4, z * 0.44, z * 0.12);
      Ht.stroke();
      Ht.fill();
    } else for (let k2 = 0; k2 < 3; k2++) {
      const a2 = (k2 - 1) * 0.95, tw = 0.7 + 0.3 * Math.sin(tm * 8 + k2 * 2), x2 = Math.sin(a2) * z * 0.95, y2 = -Math.cos(a2) * z * 0.75, m = z * (k2 === 1 ? 0.36 : 0.25) * tw;
      Ht.fillStyle = k2 === 1 ? "#FFFFFF" : "#FFE08A";
      Ht.beginPath();
      for (let q = 0; q < 8; q++) {
        const b2 = q * Math.PI / 4, R2 = q % 2 ? m * 0.3 : m;
        q ? Ht.lineTo(x2 + Math.sin(b2) * R2, y2 - Math.cos(b2) * R2) : Ht.moveTo(x2, y2 - R2);
      }
      Ht.fill();
    }
    Ht.restore();
  }
  const zBk = new Image();
  zBk.src = "media/bricks.webp";
  const zBw = { "2,0": [9, 9], "2,1": [6, 6], "2,2": [4, 4], "2,3": [8, 7], "2,4": [0, 1], "2,5": [10, 10], "0,3": [0, 1], "4,3": [0, 1], "1,4": [11, 11], "3,4": [5, 5] };
  function zVox(f2, p2, al) {
    if (!zBk.naturalWidth) return;
    const ca = Math.round(f2.c[0] - f2.n[0] * 0.5 + 2), cb = Math.round(2.5 - f2.c[1] + f2.n[1] * 0.5), w2 = (zBw[ca + "," + cb] || [3, 3])[f2.t > 3 ? 0 : 1], [o2, a2, b2] = f2.t > 3 ? [p2[3], p2[2], p2[0]] : f2.t < 2 ? [p2[3], p2[0], p2[2]] : [p2[0], p2[1], p2[3]];
    Ht.save();
    Ht.globalAlpha = al;
    Ht.beginPath();
    p2.forEach((q, k2) => k2 ? Ht.lineTo(q[0], q[1]) : Ht.moveTo(q[0], q[1]));
    Ht.closePath();
    Ht.clip();
    Ht.imageSmoothingEnabled = false;
    Ht.transform((a2[0] - o2[0]) / 16, (a2[1] - o2[1]) / 16, (b2[0] - o2[0]) / 16, (b2[1] - o2[1]) / 16, o2[0], o2[1]);
    Ht.drawImage(zBk, w2 * 16, 0, 16, 16, -0.12, -0.12, 16.24, 16.24);
    const R2 = (c, o3, x2, y2, w3, h) => {
      Ht.globalAlpha = al * o3;
      Ht.fillStyle = c;
      Ht.fillRect(x2, y2, w3, h);
    };
    if (f2.t > 3) {
      R2("#fff", 0.34, 0, 0, 16, 0.7);
      R2("#fff", 0.2, 0, 0.7, 0.7, 15.3);
      R2("#000", 0.34, 0, 15.2, 16, 0.8);
      R2("#000", 0.22, 15.3, 0, 0.7, 15.2);
    } else {
      const d2 = f2.t === 2 ? 0.1 : f2.t === 3 ? 0.48 : 0.26, g = Ht.createLinearGradient(0, 0, 0, 16);
      g.addColorStop(0, `rgba(12,6,16,${d2 * 0.6})`);
      g.addColorStop(1, `rgba(12,6,16,${d2 + 0.26})`);
      Ht.globalAlpha = al;
      Ht.fillStyle = g;
      Ht.fillRect(-1, -1, 18, 18);
      R2("#fff", 0.3, 0, 0, 16, 0.6);
      R2("#000", 0.3, 15.4, 0, 0.6, 16);
      R2("#000", 0.16, 0, 0, 0.5, 16);
    }
    if (w2 === 9 || w2 === 10 || w2 === 4) {
      const q = (K / 8 * 0.55 + ca * 0.13 + cb * 0.19) % 2.4 * 22 - 8;
      Ht.globalAlpha = al * 0.5;
      Ht.fillStyle = "#fff";
      Ht.beginPath();
      Ht.moveTo(q, -1);
      Ht.lineTo(q + 3.2, -1);
      Ht.lineTo(q - 5.8, 17);
      Ht.lineTo(q - 9, 17);
      Ht.fill();
    }
    Ht.restore();
  }
  function zBits(D) {
    const tm = K / 8, N2 = oi() ? 10 : 14, C2 = ["#6AB23F", "#865F43", "#808082", "#4AE2E8", "#FF5628", "#FACA32", "#B08C54", "#FF4500", "#FFFFFF", "#3690EA", "#FF3881", "#7EED56"], L2 = [], fk = H.h * i / (2 * Math.tan(e.fov * Math.PI / 360));
    for (let k2 = 0; k2 < N2; k2++) {
      const ph = (tm * (0.75 + 0.5 * ve(k2, 3)) + ve(k2, 1)) % 1, a2 = ve(k2, 5) - 0.5, b2 = ve(k2, 7) - 0.5;
      zt.set(a2 * (0.85 + 3.6 * ph), 3.05 + ph * (5 + 3 * ve(k2, 9)), b2 * (0.85 + 2.6 * ph) - 1.5 * ph * ph).applyMatrix4(gt.matrixWorld);
      const dz = -Q.copy(zt).applyMatrix4(e.matrixWorldInverse).z;
      if (dz < 0.5) continue;
      zt.project(e);
      L2.push([(H.x + (zt.x + 1) / 2 * H.w) * i, (H.y + (1 - zt.y) / 2 * H.h) * i, dz, (0.16 + 0.34 * ve(k2, 11)) * (1 - ph * 0.75) * gt.scale.x * fk / dz, C2[k2 % C2.length], ph]);
    }
    L2.sort((a2, b2) => b2[2] - a2[2]);
    Ht.save();
    for (const [x2, y2, , z, c, ph] of L2) {
      const w2 = Math.max(2, Math.round(z)), X0 = Math.round(x2 - w2 / 2), Y0 = Math.round(y2 - w2 / 2), q = Math.max(1, Math.round(w2 * 0.18));
      Ht.globalAlpha = D * (ph > 0.8 ? (1 - ph) * 5 : 1);
      Ht.fillStyle = "#1a120c";
      Ht.fillRect(X0 - 1, Y0 - 1, w2 + 2, w2 + 2);
      Ht.fillStyle = c;
      Ht.fillRect(X0, Y0, w2, w2);
      Ht.globalAlpha *= 0.4;
      Ht.fillStyle = "#fff";
      Ht.fillRect(X0, Y0, w2, q);
      Ht.fillStyle = "#000";
      Ht.fillRect(X0, Y0 + w2 - q, w2, q);
      Ht.fillRect(X0 + w2 - q, Y0, q, w2);
    }
    Ht.restore();
  }
  function zDeco(st2, f2, p2, lw, al) {
    if (st2 === 1.5) return zVox(f2, p2, al);
    if (f2.t < 4 || al < 0.05) return;
    const Q2 = (u, v) => [(p2[0][0] * (1 - u) + p2[1][0] * u) * (1 - v) + (p2[3][0] * (1 - u) + p2[2][0] * u) * v, (p2[0][1] * (1 - u) + p2[1][1] * u) * (1 - v) + (p2[3][1] * (1 - u) + p2[2][1] * u) * v], sz = Math.sqrt(Math.abs((p2[1][0] - p2[0][0]) * (p2[3][1] - p2[0][1]) - (p2[1][1] - p2[0][1]) * (p2[3][0] - p2[0][0])));
    if (sz < 5 * i) return;
    if (st2 === 4 && zFace(st2, Math.round(f2.c[0] + 2), Math.round(2.5 - f2.c[1]), Q2, sz, al)) {
      Ht.globalAlpha = al;
      return;
    }
    if (st2 === 1) {
      const a2 = Q2(0.16, 0.84), b0 = Q2(0.7, 0.84);
      Ht.globalAlpha = al * 0.7;
      Ht.strokeStyle = "#fff";
      Ht.lineWidth = sz * 0.1;
      Ht.beginPath();
      Ht.moveTo(a2[0], a2[1]);
      Ht.lineTo(b0[0], b0[1]);
      Ht.stroke();
    } else if (st2 === 2) {
      const W = ["#4B2BC9", "#A92BC4", "#EE3672", "#FF7A45", "#FFC857"], q4 = (u0, u1, v0, v1) => [Q2(u0, v1), Q2(u1, v1), Q2(u1, v0), Q2(u0, v0)], v = (x2, y2) => Math.max(0, Math.min(1, (3 - y2) / 6 * 0.8 + (x2 + 2.5) / 5 * 0.2)), P2 = q4(0.1, 0.9, 0.25, 0.9), g = Ht.createLinearGradient(P2[0][0], P2[0][1], P2[3][0], P2[3][1]);
      g.addColorStop(0, zPalAt(W, v(f2.c[0], f2.c[1] + 0.5)));
      g.addColorStop(1, zPalAt(W, v(f2.c[0], f2.c[1] - 0.5)));
      const pg2 = (L0, c) => {
        Ht.fillStyle = c;
        Ht.beginPath();
        L0.forEach((q, k2) => k2 ? Ht.lineTo(q[0], q[1]) : Ht.moveTo(q[0], q[1]));
        Ht.closePath();
        Ht.fill();
      };
      Ht.globalAlpha = al;
      pg2(P2, g);
      Ht.globalAlpha = al * 0.3;
      pg2([Q2(0.1, 0.9), Q2(0.5, 0.9), Q2(0.1, 0.44)], "#fff");
      Ht.globalAlpha = al * 0.35;
      Ht.strokeStyle = "#5b2a4d";
      Ht.lineWidth = Math.max(0.6, sz * 0.02);
      Ht.beginPath();
      P2.forEach((q, k2) => k2 ? Ht.lineTo(q[0], q[1]) : Ht.moveTo(q[0], q[1]));
      Ht.closePath();
      Ht.stroke();
    } else if (st2 > 5) {
      const ca = Math.round(f2.c[0] + 2), cb = Math.round(2.5 - f2.c[1]), pg2 = (P2, c) => {
        Ht.fillStyle = c;
        Ht.beginPath();
        P2.forEach(([u, v], k2) => {
          const z = Q2(u, v);
          k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
        });
        Ht.fill();
      };
      const tm = K / 8, el = (cu, cv, ru, rv2, c) => {
        Ht.fillStyle = c;
        Ht.beginPath();
        for (let k2 = 0; k2 <= 18; k2++) {
          const a2 = k2 / 18 * 6.2832, z = Q2(cu + Math.cos(a2) * ru, cv + Math.sin(a2) * rv2);
          k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
        }
        Ht.fill();
      }, cv0 = (P2, c, w2) => {
        Ht.strokeStyle = c;
        Ht.lineWidth = sz * w2;
        Ht.beginPath();
        P2.forEach(([u, v], k2) => {
          const z = Q2(u, v);
          k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
        });
        Ht.stroke();
      }, bow = (cu, cv, ru, rv2, a0, a1) => Array.from({ length: 13 }, (_0, k2) => {
        const a2 = a0 + (a1 - a0) * k2 / 12;
        return [cu + Math.cos(a2) * ru, cv + Math.sin(a2) * rv2];
      }), eye = cb === 4 && (ca === 1 || ca === 3), bl = tm % 3.1 < 0.13, look = Math.max(-1, Math.min(1, zW * 0.4)) * 0.1;
      if (st2 > 9) {
        if (eye) {
          el(0.5, 0.48, 0.34, 0.36, "#fff");
          el(0.5 + look * 1.6, 0.46, 0.17, bl ? 0.03 : 0.19, "#0B0B0C");
        } else if (ca === 2 && cb === 4) el(0.5, 0.46, 0.17, 0.12, st2 === 13 ? "#fff" : "#0B0B0C");
      } else if (st2 === 6) {
        const nv = "#001935";
        if (eye) {
          cv0(bow(0.5, 0.6, 0.27, 0.24, Math.PI * 1.08, Math.PI * 1.92), nv, 0.095);
          el(0.5, 0.2, 0.17, 0.09, "#FF9AC8");
        } else if (ca === 2 && cb === 4) cv0(bow(0.5, 0.62, 0.2, 0.2, Math.PI * 1.15, Math.PI * 1.85), nv, 0.08);
        else if (ca === 0 && cb === 3) {
          const c = Q2(0.5, 0.5);
          zHeart(c[0], c[1], sz * (0.3 + 0.04 * Math.sin(tm * 5)), 0, "#FF492F");
        } else if (ca === 4 && cb === 3) {
          const g = "#00B85A";
          cv0([[0.24, 0.42], [0.24, 0.72], [0.68, 0.72]], g, 0.1);
          cv0([[0.76, 0.58], [0.76, 0.28], [0.32, 0.28]], g, 0.1);
          pg2([[0.62, 0.9], [0.88, 0.72], [0.62, 0.54]], g);
          pg2([[0.38, 0.46], [0.12, 0.28], [0.38, 0.1]], g);
        }
      } else if (st2 === 7) {
        const dk0 = "#3A0F00";
        if (eye) {
          el(0.5, 0.44, 0.36, 0.36, "#fff");
          el(0.5 + look * 1.6, 0.42, 0.15, bl ? 0.03 : 0.16, dk0);
          const up = ca === 3 ? 0.1 + 0.04 * Math.sin(tm * 2.4) : 0;
          cv0(ca === 3 ? [[0.14, 0.84 + up * 0.4], [0.86, 0.94 + up]] : [[0.14, 0.9], [0.86, 0.82]], dk0, 0.1);
        } else if (ca === 2 && cb === 4) cv0([[0.26, 0.34], [0.5, 0.27], [0.78, 0.42]], dk0, 0.085);
        else if (ca === 0 && cb === 3) {
          el(0.5, 0.5, 0.44, 0.44, "#fff");
          pg2([[0.5, 0.84], [0.84, 0.48], [0.62, 0.48], [0.62, 0.18], [0.38, 0.18], [0.38, 0.48], [0.16, 0.48]], "#FF4500");
        } else if (ca === 4 && cb === 3) {
          el(0.5, 0.5, 0.44, 0.44, "#fff");
          pg2([[0.5, 0.16], [0.84, 0.52], [0.62, 0.52], [0.62, 0.82], [0.38, 0.82], [0.38, 0.52], [0.16, 0.52]], "#7193FF");
        }
      } else {
        const ink = "#0E0E10", g = "#00F593";
        if (eye) {
          pg2([[0.1, 0.14], [0.9, 0.14], [0.9, 0.86], [0.1, 0.86]], ink);
          const y0 = bl ? 0.46 : 0.26, y1 = bl ? 0.54 : 0.74, a2 = 0.28 + look, b0 = 0.72 + look;
          pg2([[a2, y0], [b0, y0], [b0, y1], [a2, y1]], g);
          if (!bl) pg2([[a2 + 0.06, y1 - 0.18], [a2 + 0.2, y1 - 0.18], [a2 + 0.2, y1 - 0.05], [a2 + 0.06, y1 - 0.05]], "#fff");
        } else if (ca === 2 && cb === 4) {
          const o2 = 0.1 + 0.1 * Math.abs(Math.sin(tm * 6.5) * Math.sin(tm * 2.3));
          pg2([[0.24, 0.36 - o2], [0.76, 0.36 - o2], [0.76, 0.36 + o2], [0.24, 0.36 + o2]], ink);
        } else if ((ca === 0 || ca === 4) && cb === 3) {
          el(0.5, 0.5, 0.46, 0.46, ink);
          el(0.5, 0.5, 0.32, 0.32, g);
          el(0.5, 0.5, 0.19, 0.19, ink);
        } else if (ca === 2 && cb === 1) {
          const on = tm % 1.2 < 0.75;
          el(0.5, 0.5, 0.34, 0.34, ink);
          el(0.5, 0.5, 0.23, 0.23, on ? "#FF2D46" : "#5A1020");
        }
      }
    } else if (st2 === 5) {
      const pg2 = (L0, c, a2) => {
        Ht.globalAlpha = al * a2;
        Ht.fillStyle = c;
        Ht.beginPath();
        L0.forEach((q, k2) => {
          const z = Q2(q[0], q[1]);
          k2 ? Ht.lineTo(z[0], z[1]) : Ht.moveTo(z[0], z[1]);
        });
        Ht.closePath();
        Ht.fill();
      }, t2 = (ve(Math.round(f2.c[0] * 3 + f2.c[1] * 7) + 40, 2) - 0.5) * 0.1;
      pg2([[0.17 + t2, 0.12], [0.9, 0.14 + t2], [0.86 + t2, 0.87], [0.13, 0.85 - t2]], "#000", 0.1);
      pg2([[0.14 + t2, 0.16], [0.87, 0.18 + t2], [0.84 + t2, 0.9], [0.11, 0.88 - t2]], "#fff", 0.13);
    } else if (st2 === 4) {
      const blue = Math.round(2.5 - f2.c[1]) === 0;
      Ht.fillStyle = blue ? "#D4FF3A" : "#1B0616";
      Ht.globalAlpha = al * (blue ? 0.9 : 0.3);
      for (let u = 0; u < 4; u++) for (let v = 0; v < 4; v++) {
        const c = Q2((u + 0.5) / 4, (v + 0.5) / 4);
        Ht.beginPath();
        Ht.arc(c[0], c[1], sz * 0.105 * (1 - u * 0.24), 0, 6.3);
        Ht.fill();
      }
    }
  }
  window.__pose = () => {
    const d = DIM[zTg >= 0 && zTp > 0.5 ? zTg : zCur];
    return { ...poseOf(gt, e, { left: H.x, top: H.y, width: H.w, height: H.h }), l: d.l, f: d.f, s: d.s };
  };
  function E(D, dk, at, q) {
    if (D <= 0.01 || window.__lift) return; // the page has the arrow now
    const st2 = dk.st || 0;
    gt.updateMatrixWorld();
    const fr = Math.floor(K), line = dk.l, face = dk.f, side = dk.s, lw = at * i * Math.min(1, 0.3 + zSr / 90) * (st2 === 4 ? 1.35 : 1);
    const pt = aqV.map((p2, a2) => {
      zt.set(p2[0], p2[1], p2[2]).applyMatrix4(gt.matrixWorld).project(e);
      const w2 = (k2) => (ve(a2 * 3 + k2, fr) - 0.5) * (st2 === 3 ? 3 : st2 === 1 || st2 === 1.5 ? 0.25 : 1.1) * i;
      return [(H.x + (zt.x + 1) / 2 * H.w) * i + w2(0), (H.y + (1 - zt.y) / 2 * H.h) * i + w2(1), zt.z];
    });
    const c = gt.worldToLocal(zC.copy(e.position));
    const vis = [];
    for (const f2 of aqF) {
      const x2 = c.x - f2.c[0], y2 = c.y - f2.c[1], z = c.z - f2.c[2];
      if (x2 * f2.n[0] + y2 * f2.n[1] + z * f2.n[2] <= 0 || f2.v.some((a2) => pt[a2][2] > 1)) continue;
      f2.d = x2 * x2 + y2 * y2 + z * z;
      vis.push(f2);
    }
    vis.sort((a2, b2) => b2.d - a2.d);
    Ht.lineCap = Ht.lineJoin = "round";
    if (st2 > 5 && q > 0.9) zKit(st2, D, pt);
    if (st2 === 1.5 && q > 0.9) zBits(D);
    if (st2 === 4 && q > 0.9) zTrail(st2, D);
    if (st2 === 4 && q > 0.9) zCape(D);
    if ((st2 === 1 || st2 === 2 || st2 > 3 || st2 === 1.5) && q > 0.9) for (const pass of [0, 1]) {
      Ht.globalAlpha = D * (pass || st2 === 4 ? 1 : 0.2);
      Ht.strokeStyle = Ht.fillStyle = pass ? "#fff" : st2 === 4 ? "#0B0716" : st2 === 5 ? "#7a1c2c" : "#000";
      Ht.lineWidth = lw * (pass ? 4.6 : 6);
      Ht.beginPath();
      const o2 = pass ? 0 : lw * 2.4;
      for (const f2 of vis) {
        f2.v.forEach((a2, k2) => k2 ? Ht.lineTo(pt[a2][0] + o2 * 0.6, pt[a2][1] + o2) : Ht.moveTo(pt[a2][0] + o2 * 0.6, pt[a2][1] + o2));
        Ht.closePath();
      }
      Ht.stroke();
      Ht.fill();
    }
    if (st2 === 3 && q > 0.9) for (const [w2, a2] of [[17, 0.3], [10, 0.55], [6, 0.95]]) {
      Ht.globalAlpha = D * a2;
      Ht.strokeStyle = Ht.fillStyle = "#000";
      Ht.lineWidth = lw * w2;
      Ht.beginPath();
      for (const f2 of vis) {
        f2.v.forEach((a3, k2) => k2 ? Ht.lineTo(pt[a3][0], pt[a3][1]) : Ht.moveTo(pt[a3][0], pt[a3][1]));
        Ht.closePath();
      }
      Ht.stroke();
      Ht.fill();
    }
    for (const f2 of vis) {
      Ht.globalAlpha = D * ro(q * 1.6 - f2.r[0] * 0.6);
      Ht.fillStyle = Ht.strokeStyle = zFill(st2, f2, face, side);
      Ht.lineWidth = 1;
      Ht.beginPath();
      f2.v.forEach((a2, k2) => k2 ? Ht.lineTo(pt[a2][0], pt[a2][1]) : Ht.moveTo(pt[a2][0], pt[a2][1]));
      Ht.closePath();
      Ht.fill();
      Ht.stroke();
      if (st2) zDeco(st2, f2, f2.v.map((a2) => pt[a2]), lw, D * ro(q * 1.6 - f2.r[0] * 0.6));
      const ln = st2 === 3 ? zPalAt(zNeon, (3 - f2.c[1]) / 6) : st2 === 1 ? "#4A0310" : line;
      Ht.strokeStyle = ln;
      for (let k2 = 0; k2 < 4; k2++) {
        const seam = !f2.e[k2];
        if (seam && st2 === 5) continue;
        const g = ro(q * 1.6 - f2.r[k2] * 0.6);
        if (g <= 0) continue;
        const a2 = pt[f2.v[k2]], b2 = pt[f2.v[(k2 + 1) % 4]];
        Ht.globalAlpha = seam ? D * 0.6 : D;
        Ht.lineWidth = (seam ? lw * 0.55 : lw) * (st2 === 1.5 ? 0.5 : 1);
        Ht.beginPath();
        Ht.moveTo(a2[0], a2[1]);
        Ht.lineTo(a2[0] + (b2[0] - a2[0]) * g, a2[1] + (b2[1] - a2[1]) * g);
        if (st2 === 3) {
          const w1 = Ht.lineWidth *= 1.45;
          Ht.globalAlpha = D * 0.16;
          Ht.lineWidth = w1 * 5.5;
          Ht.stroke();
          Ht.globalAlpha = D * 0.3;
          Ht.lineWidth = w1 * 2.8;
          Ht.stroke();
          Ht.globalAlpha = seam ? D * 0.75 : D;
          Ht.lineWidth = w1;
          Ht.stroke();
          if (!seam) {
            Ht.strokeStyle = "#fff";
            Ht.globalAlpha = D * 0.7;
            Ht.lineWidth = w1 * 0.3;
            Ht.stroke();
            Ht.strokeStyle = ln;
          }
        } else Ht.stroke();
      }
    }
    Ht.globalAlpha = D;
    Ht.globalAlpha = 1;
  }
  function Z(D, J) {
    X.copy(D).negate(), tt.copy(e.position).sub(gt.position), zF > 0 && tt.lerp(zC.set(-Math.cos(zA), -Math.sin(zA), 0).multiplyScalar(tt.length()), zF), tt.addScaledVector(X, -tt.dot(X)).normalize(), k.crossVectors(X, tt), L.makeBasis(k, X, tt), Qt.setFromRotationMatrix(L), J && Qt.multiply(De.setFromAxisAngle(x.set(0, 1, 0), J)), gt.quaternion.copy(Qt);
  }
  const zLab = Je("#dim");
  const zTexOf = (o2, k2) => k2 === 5 ? o2.L : o2.D;
  function zPal(k2, c) {
    const m = DIM[k2];
    n["uInk" + c].value = zHex(m.ink);
    n["uHot" + c].value = zHex(m.hot);
    [0, 1, 2].forEach((q) => n["g" + c + q].value = zHex(m.g[q]));
    n["p" + c].value = k2 === 5 ? 0 : k2;
    n["uH" + c].value = k2 % 5 ? 0 : 1;
    zSolPal(k2, c);
    zGalPal(k2, c);
    zStPal(k2, c);
    b.forEach((o2) => o2.m.material.uniforms["t" + c].value = zTexOf(o2, k2));
  }
  function zSet(k2) {
    zSwap = zTg === k2;
    zCur = k2;
    zTg = -1;
    zTp = zPo = 0;
    const m = DIM[k2];
    zPal(k2, "A");
    zPal(k2, "B");
    n.uSh.value = [...m.sh];
    zSz = [...m.sz];
    n.uR.value = n.uTw.value = n.uWp.value = 0;
    n.uCalm.value = k2 % 5 ? 0.28 : 1;
    zSwap = 0;
    ee = m.li ? 0 : 1;
    Wn.classList.toggle("night", !m.li);
    Wn.classList.toggle("paper", !!m.li);
  }
  function zGo(k2, t2) {
    zFq = 0;
    zTg = k2;
    zTp = zPo = 0;
    zFade = !zIn && k2 === zHome;
    zBz = k2 % 5 === 0 && !zFade;
    zReal = zBz && !zIn ? 1 : 0;
    zDur = zFade ? 0.8 : zBz ? 1.9 : zBq ? zBurstT[Math.min(5, 5 - zBq.length)] * 0.7 : zDr[k2] || 1.25;
    if (zFade) {
      zSay(-1);
      const li = DIM[k2].li;
      Wn.classList.toggle("night", !li);
      Wn.classList.toggle("paper", !!li);
    }
    zPal(k2, "B");
  }
  const zSay = (k2) => {
    if (!zLab) return;
    if (k2 < 0) {
      zLab.classList.remove("on");
      return;
    }
    zLab.textContent = k2 < 0 ? "" : DIM[k2].n + (k2 === 5 ? " mode" : k2 === 0 ? "Dark mode" : zQk(k2) ? "" : " dimension");
    zLab.style.color = k2 < 0 ? "" : DIM[k2].lab || DIM[k2].l;
    if (k2 >= 0) zLab.classList.toggle("comic", false);
    if (k2 >= 0) zLab.classList.toggle("pin", k2 === 4);
    if (k2 >= 0) zLab.classList.toggle("px", k2 === 7);
    zLab.classList.toggle("on", k2 >= 0);
  };
  function zUni(at) {
    {
      const go = zTg >= 0 && zBz && zReal, stop = zReal && zCur % 5 === 0 && zTg < 0 ? Math.pow(zAr, 9) : 0, out = 1 - Le(0.74, 1, zPo);
      const tg = zIn ? 0.06 * Le(0.25, 0.9, zCe) * (1 - Le(0.5, 1, zPo)) : go ? Math.pow(Le(0.56, 0.86, zTp), 1.3) * (0.45 + 0.55 * out) : 0.3 * stop, gg2 = zIn ? 0.06 * Le(0.1, 0.5, zPo) * (1 - Le(0.55, 0.95, zPo)) : go ? Le(0.68, 0.92, zTp) : 0.5 * stop, pp = zIn ? 0.09 * Le(0.3, 1, zCe) * (1 - Le(0.6, 1, zPo)) : go ? Math.pow(Le(0.52, 0.9, zTp), 1.6) * (0.7 + 0.3 * out) : 0.6 * stop;
      const f2 = (v, q) => v + (q - v) * (q > v ? 0.3 : 0.3);
      zFlr = f2(zFlr, tg);
      zGl = f2(zGl, gg2);
      zPr = f2(zPr, pp);
      zFlt += 0.016 * (0.35 + 0.65 * zTs) * (0.7 + 1.1 * zFlr);
      const u = zBurst.material.uniforms;
      u.uFl.value = zFlr;
      u.uNt.value = go ? 1 : 0;
      u.uFt.value = zFlt;
      zBurst.visible = zFlr > 4e-3;
    }
    M.set(Y.x, Y.y, me.far).project(e);
    zCx = (H.x + (M.x + 1) / 2 * H.w) * i;
    zCy = (H.y + (1 - M.y) / 2 * H.h) * i;
    const di = Math.hypot(H.w, H.h) * i;
    n.uC.value = [zCx, Ai.height - zCy];
    n.uCn.value = [M.x, M.y];
    n.uVw.value = [H.w * i, H.h * i];
    n.uDi.value = di * 0.55;
    if (zTg < 0) return;
    const t2 = zPo, m = t2 * t2 * (3 - 2 * t2), A2 = DIM[zCur], B = DIM[zTg];
    if (zFade) {
      n.uR.value = -1 - m;
      n.uTw.value = n.uWp.value = 0;
    } else n.uR.value = (di * 0.6 + 1.15 * Math.hypot(zCx - (H.x + H.w / 2) * i, zCy - (H.y + H.h / 2) * i)) * (0.1 * t2 / (1.1 - t2));
    if (!zFade) n.uTw.value = (zBz ? 1.9 : 0.9) * Math.pow(Math.sin(Math.PI * t2), 2);
    if (!zFade) n.uWp.value = Math.sin(Math.PI * Math.min(1, t2 * 1.02));
    n.uSh.value = A2.sh.map((v, q) => v + (B.sh[q] - v) * m);
    n.uCalm.value = (zCur % 5 ? 0.28 : 1) * (1 - m) + (zTg % 5 ? 0.28 : 1) * m;
    zSz = A2.sz.map((v, q) => v + (B.sz[q] - v) * m);
  }
  function zPath(at) {
    const R2 = n.uR.value;
    for (let q = 0; q <= 120; q++) {
      const a2 = q / 120 * Math.PI * 2, p2 = R2 * (1 + 0.045 * Math.sin(a2 * 5 + at * 5) + 0.025 * Math.sin(a2 * 11 - at * 8));
      q ? Ht.lineTo(zCx + Math.cos(a2) * p2, zCy - Math.sin(a2) * p2) : Ht.moveTo(zCx + Math.cos(a2) * p2, zCy - Math.sin(a2) * p2);
    }
    Ht.closePath();
  }
  zSet(Ot === "intro" ? 5 : 0);
  try {
    _e.compile(t, e);
  } catch {
  }
  zReady.then(() => [1, 2, 3, 4].forEach((k2) => setTimeout(() => {
    const T2 = [...k2 === 4 ? [] : zGTex(k2).slice(0, 12), ...(STK[k2] || []).filter(Boolean).map(zStTex)];
    T2.forEach((x2, q) => setTimeout(() => requestAnimationFrame(() => _e.initTexture(x2)), 80 + q * 45));
  }, 2600 + k2 * 900)));
  function ot(D) {
    if (requestAnimationFrame(ot), !$) return;
    let J = Math.min(0.1, (D - ht) / 1e3);
    zSlow = zSlow * 0.95 + J * 0.05;
    J = zJm = zJm + (J - zJm) * 0.3;
    if (D - zChk > 1500) {
      zChk = D;
      if (zSlow > 0.026 && i > 0.8) {
        i = Math.max(0.8, i * 0.78);
        _e.setPixelRatio(i);
        wt();
      }
    }
    ht = D;
    let at = D / 1e3, q = window.__ft5 != null ? window.__ft5 : (D - Pt) / 1e3 * 1.7;
    K += J * 8;
    let St = pg.getBoundingClientRect(), ct = so.getBoundingClientRect();
    ne = 0, ke = Lt(ke, Math.abs((window.__sy || 0) - re) / Math.max(J, 0.016) / vt, 0.2), re = window.__sy || 0, Ot === "land" && (ie = 1 - Le(0, 1, (D - se) / 800), ie <= 0 && (Ot = "idle"));
    let nt = ie * ie * (3 - 2 * ie);
    H.x = Lt(ct.left, 0, nt), H.y = Lt(ct.top, 0, nt), H.w = Math.max(1, Lt(ct.width, mt, nt)), H.h = Math.max(1, Lt(ct.height, vt, nt));
    let Mt = H.y < vt && H.y + H.h > 0, It = Le(0.015, 0.3, ne), kt = Le(0.06, 0.3, ne) * (1 - Le(0.56, 0.72, ne)), we = Le(0.44, 0.58, ne), Se = Le(0.58, 0.68, ne), Re = Le(0.62, 0.88, ne);
    Wn.classList.toggle("diving", ne > 0.01), Wn.classList.toggle("settled", ne > 0.84), Wn.classList.toggle("blitz", te > 0.3 || zS > 0.4 || zTg >= 0 && !zFade || zCur % 5 > 0 && !(zFade && zTp > 0.5));
    if (zIn) {
      if (Ot === "intro") {
        zS = Math.max(zS, Le(0.65, 1.3, q));
        zCe = Math.max(zCe, Le(1.95, 2.8, q));
        zLa = Math.max(zLa, Math.pow(ro((q - 3) / 0.75), 1.8));
        zFl = Math.max(zFl, ro((q - 2.45) / 1.3));
      } else {
        zS = Math.min(1, zS + J / 0.3);
        zCe = Math.min(1, zCe + J / 0.4);
        zLa = Math.min(1, zLa + J / 0.8);
        zFl = Math.min(1, zFl + J / 0.8);
      }
      if (zFl > 0 && zTg < 0) zGo(0, 1);
      zTp = zPo = zFl;
      if (zFl >= 1) {
        zSet(0);
        zIn = 0;
        zLa = zCe = 0;
        zAr = 1;
        zAuto = 1;
        zS = 1;
        zSv = 0;
      }
    } else {
      if (Ot !== "intro") zAr = Math.max(0, zAr - J / (zCur % 5 ? 1 : 1.6));
      const on = zOnF() && Ot === "idle", site = zCur % 5 > 0;
      if (!on) {
        zLap = 0;
        if (zBq) {
          zBq = null;
          zSay(-1);
        }
      }
      if (zTg >= 0 && !on && zTg !== zHome && (zTp -= J / zDur * 1.5) <= 0) {
        zSet(zCur);
        zLa = zCe = zAr = 0;
        zAuto = 0;
        zSv = 0;
        zHold = 0;
        zOff = 0;
        zNext = zDw[zCur] || 2;
      } else if (zTg >= 0) {
        zTs = 1;
        if (on || zTg === zHome) zTp += J * zTs / zDur;
        if (zBz) {
          zCe = Le(0.06, 0.62, zTp);
          zLa = Math.pow(ro((zTp - 0.72) / 0.28), 1.6);
          zPo = ro((zTp - 0.7) / 0.3);
          if (zFq) {
            zCe = Le(0, 0.36, zTp);
            zLa = Math.pow(ro((zTp - 0.3) / 0.6), 1.6);
            zPo = 1 - Math.pow(1 - ro((zTp - 0.1) / 0.86), 2.6);
          }
        } else zPo = zBq ? 1 - Math.pow(1 - zTp, 2.2) : zTp;
        zPo > (zFq ? 0.86 : 0.2) && !zBq && zSay(zQk(zTg) && zPo > 0.3 ? zTg : -1);
        if (zTp >= 1) {
          const k2 = zTg;
          zSet(k2);
          zLa = zCe = 0;
          zAr = zBz ? 1 : 0;
          if (!zFade) {
            zAuto = on || k2 % 5 ? 0 : 1;
            zS = 1;
            zSv = 0;
          }
          zFade = 0;
          zHold = 0;
          zNext = zBq ? zBurstT[Math.min(5, 5 - zBq.length)] * 0.3 : k2 === zHome ? 2 : zDw[k2] || 3.8;
          zOff = 0;
          zLt = 0;
          if (k2 === 0 || k2 === 5) {
            if (on && k2 !== zHome) {
              zHome = k2;
              zLap++;
              zNext = 2 + zLapStep * zLap;
            }
            if (!on) zSay(-1);
          }
          if (on && !zBq) zSay(k2);
        }
      } else if (on) {
        zOff = 0;
        zLt += J;
        site && !zBq && zLt > 2.6 && zSay(-1);
        zHold += J;
        if (zHold > zNext) {
          if (zBq) {
            zBq.length ? zGo(zBq.shift(), 0) : (zBq = null, zGo(zHome ? 0 : 5, 2.1), zFq = 1, zDur = 1.05, zLab && zLab.classList.add("on"));
          } else if (zCur === zHome) zGo(1, 2.1);
          else if (zNX[zCur]) zGo(zNX[zCur], 2.1);
          else {
            zBq = zHome ? [...zBurstBack] : [...zBurstRun];
            zGo(zBq.shift(), 0);
            if (zLab) {
              zLab.classList.remove("pin", "px");
              zLab.style.color = "#fff";
              zLab.textContent = "and 100+ more sites";
              zLab.classList.add("on");
            }
          }
        }
        if (zTg < 0 && zCur === zHome && zLap && zLt > 1.2 && zLab) {
          const w2 = Math.ceil(zNext - zHold), t2 = w2 > 0 ? "Keep holding " + w2 : "";
          if (t2 && zLab.textContent !== t2) zLab.textContent = t2;
          zLab.style.color = DIM[zCur].l;
          zLab.classList.toggle("on", !!t2);
        }
      } else if (site) {
        zOff += J;
        zLt += J;
        zLt > 2.6 && zSay(-1);
        if (zOff > 0.12) zGo(zHome, 0.8);
      } else {
        zHold = 0;
        zNext = 2;
        zSay(-1);
      }
    }
    {
      const g = Math.max(zReal && zTg >= 0 && zBz ? Math.pow(zTp, 2.2) : Math.pow(zCe, 1.6), zReal && zBz && zTg < 0 ? Math.pow(zAr, 14) : zAr * zAr), w2 = 0;
      kt = Math.max(kt, g, w2 * 0.8);
      if (zReal && zTg >= 0 && zBz) ye = Lt(ye, 8 + 100 * Math.pow(zTp, 3.2), Math.min(1, J * 14));
      else if (zReal && zBz && zAr > 0.12) ye = Lt(ye, 0.7, Math.min(1, J * 16));
      else if (g > 0) ye = Math.max(ye, 46 * g);
      if (w2 > 0) ye = Math.max(ye, 30 * w2);
    }
    let li = 0, an = 0.2, yn = 1, Xn = 0, Ei = 1, Gs = me.cam(), wi = me.look();
    if (zBn = Lt(zBn, zCur % 5 > 0 && !zFade && !(zTg >= 0 && zBz) ? 1 : 0, Math.min(1, J * (zTg >= 0 && zBz ? 3 : 0.9))), an = (0.11 + 0.89 * zBn * zBn * (3 - 2 * zBn)) * (1 - 0.85 * Math.max(zCe, zAr * zAr * (3 - 2 * zAr))), (Ot === "intro" || Ot === "land") && (yn = window.__ft5 != null ? Math.min(1, q / 1.6) : Le(0.1, 0.65, q), Xn = 0.5 * Le(2.1, 2.6, q) * (ee ? 0 : 1), Ot === "intro" && q > 3.8 && window.__ft5 == null && Ve()), st.set(...me.rest()), j.set(...me.arc()), Ti(me.far, at, an, Y), lt.set(Y.x, Y.y, me.far), Re <= 0) {
      let ue = It, Mn = 1 - ue;
      he.set(0, 0, 0).addScaledVector(st, Mn * Mn).addScaledVector(j, 2 * Mn * ue).addScaledVector(lt, ue * ue), he.y += Math.sin(at * 1.6) * 0.05 * (1 - ue), O.copy(j).sub(st).multiplyScalar(2 * Mn).addScaledVector(M.copy(lt).sub(j), 2 * ue).normalize(), x.set(0.12, -1, -0.6).normalize(), O.lerp(x, 1 - Le(0, 0.12, ue)).normalize(), (() => {
        const cx = H.x + H.w / 2, cy = H.y + H.h / 2, on = zOnF() && Ot === "idle" ? 1 : 0;
        let rT = 2;
        if (on && Ee) {
          const za = Lt(me.rest()[2], oi() ? -3.4 : -0.7, zS);
          zC.set((zPx - H.x) / H.w * 2 - 1, 1 - (zPy - H.y) / H.h * 2, 0.5).unproject(e).sub(e.position);
          const tt0 = (za - e.position.z) / Math.min(-1e-3, zC.z);
          Ti(za, at, an, V);
          const dx2 = e.position.x + zC.x * tt0 - V.x, dy = e.position.y + zC.y * tt0 - V.y, q0 = Math.hypot(dx2, dy);
          if ((zMv || zS < 0.9) && q0 > 0.7) {
            zMv = 0;
            const na = Math.atan2(dy, dx2), dl = na - zT;
            zT += Math.atan2(Math.sin(dl), Math.cos(dl));
          }
        } else {
          const dl = Math.PI / 2 - zA;
          zT = zA + Math.atan2(Math.sin(dl), Math.cos(dl));
        }
        zRr = Lt(zRr, rT, Math.min(1, J * 9));
        if (on) zAuto = 0;
        if (Ot === "intro" || zIn) {
        } else if (zTg >= 0 && !zFade) {
          zS = Math.min(1, zS + J / 0.5);
          zSv = 0;
        } else if (zAuto) {
          const v = ro(zAr / 0.8);
          zS = v * v * v * (v * (v * 6 - 15) + 10);
          if (zAr <= 0) zAuto = 0;
        } else {
          const w2 = on ? 8 : 3.4;
          for (let n3 = 0; n3 < 4; n3++) {
            zSv += (((on || zCur % 5 && !zFade ? 1 : 0) - zS) * w2 * w2 - 2 * w2 * zSv) * J / 4;
            zS += zSv * J / 4;
          }
          zS = ro(zS);
        }
        const h = J / 4;
        for (let n3 = 0; n3 < 4; n3++) {
          const df = zT - zA;
          zW += (df * (on ? 64 : 11) - zW * (on ? 16 : 6.6)) * h;
          zW = Math.max(-5.5, Math.min(5.5, zW));
          zA += zW * h;
        }
        if (Ot === "intro") {
          const w2 = 0.26 * Le(1, 1.4, q);
          zA = Math.PI / 2 + Math.sin((q - 1) * 3.4) * w2;
          zW = Math.cos((q - 1) * 3.4) * w2 * 8;
        }
        const g = 1 - Le(0, 0.06, ue), s2 = zS;
        zF = s2 * g;
        if (g <= 0) return;
        const cc = Math.max(zCe, zAr * zAr * (3 - 2 * zAr)), tl = 0.42 + 0.4 * cc, R2 = me.rest(), rr = Lt(R2[1], zRr, s2 * s2) * (1 - 0.82 * cc), c = Math.cos(zA), n2 = Math.sin(zA), lean = Math.max(-0.6, Math.min(0.6, zW * 0.12));
        he.lerp(M.set(c * rr, n2 * rr + Math.sin(at * 1.6) * 0.05, Lt(R2[2], oi() ? -3.4 : -0.7, s2) - zLa * 11 - 11 * zAr * zAr * zAr), g);
        Ti(he.z, at, an, V);
        he.x += V.x;
        he.y += V.y;
        O.lerp(M.set(-c * tl, -n2 * tl, -1).normalize(), zF).normalize();
      })(), gt.position.copy(he), Z(O, -0.55 * (1 - zF) + Math.sin(at * 0.8) * 0.12 * (1 - ue) + ue * 1.2), Ei = ue > 0.97 ? 0 : 1;
    } else {
      let ue = Re;
      he.set(0, 0, me.far).lerp(M.set(...me.logo()), 1 - Math.pow(1 - ue, 3)), gt.position.copy(he), Qt.setFromUnitVectors(dt, oe), De.identity(), gt.quaternion.copy(Qt).slerp(De, Le(0.35, 1, ue)), gt.rotateY(Math.sin(at * 0.6) * 0.25 * Le(0.8, 1, ue)), Ei = Le(0, 0.08, ue);
    }
    gt.scale.setScalar(Re > 0 ? 0.21 : 0.25);
    gt.scale.setScalar(Re > 0 ? 0.21 : Lt(0.25, 0.4, zF * zF));
    {
      const c = DIM[zCur].st, b0 = Math.abs(Math.sin(at * 4.6));
      if (c === 1.5) gt.scale.multiplyScalar(1.22);
      else if (c === 3) gt.scale.multiplyScalar(1.18);
      else if (c > 5) {
        gt.scale.multiplyScalar(1.32);
        gt.rotateY(Math.sin(at * 2.6) * 0.16);
      } else if (c === 4) gt.rotateY(Math.sin(at * 3.1) * 0.13);
    }
    {
      const f2 = (1 - Le(0, 0.06, ne)) * (Ot === "intro" ? 0 : 1) * (1 - zF);
      if (f2 > 0) {
        k.setFromMatrixColumn(e.matrixWorld, 0);
        X.setFromMatrixColumn(e.matrixWorld, 1);
        gt.rotateOnWorldAxis(X, zMx * 0.3 * f2);
        gt.rotateOnWorldAxis(k, zMy * 0.22 * f2);
      }
    }
    zQs = Lt(zQs, (zQk(zCur) || zQk(zTg) || zBq) && !zFade ? 1 : 0, Math.min(1, J * 6));
    zBv = Lt(zBv, zBq ? (6 - zBq.length) / 6 : 0, Math.min(1, J * 8));
    zPg = zCur === 1 ? ro(zHold / 6) : zTg === 1 ? 0 : zPg;
    let Hs = (zCur % 5 && !zFade ? 24 + 34 * zQs + 60 * zBv : 1.5) + (Ot === "intro" ? 2.5 * Le(0.7, 1.2, q) : 0) + kt * 30 + Math.min(12, ke * 16) * (1 - Re) + te * (zCur === 3 && zTg < 0 ? 0.8 : zCur % 5 ? 5 : 10);
    ye = Lt(ye, Hs, Math.min(1, J * 3)), li = kt * 16 + te * 10 + zQs * 12 + zBv * 12 + Math.max(zCe, zAr * zAr) * 4, Xn = Math.max(Xn, kt * 0.95 * (1 - we) + te * 0.35 * (n.uCalm.value > 0.9 ? 1 : 0)), Ti(me.lookAhead, at, an, et);
    let ci = -((Ti(-20, at, an, { x: 0, y: 0 }).x - Ti(-8, at, an, { x: 0, y: 0 }).x) / 12) * me.roll * 0.46 * (1 - Re), Ws = Le(0.1, 0.35, ne);
    Rt.set(...Gs).lerp(M.set(0, 0, 4.6), Ws).lerp(M.set(...me.endCam), Re), Ut.x += 0, zSx2 = Lt(zSx2, zMx, Math.min(1, J * 4)), zSy2 = Lt(zSy2, zMy, Math.min(1, J * 4)), Rt.x += Math.sin(at * 23) * 0.012 * kt, Rt.y += Math.cos(at * 19) * 0.012 * kt, Ut.set(...wi).lerp(M.set(et.x * 0.7, et.y * 0.7, -12), Ws).lerp(M.set(...me.endLook), Re), (() => {
      const pf = zBn;
      Ut.x += et.x * 0.34 * pf;
      Ut.y += et.y * 0.3 * pf;
    })(), e.position.copy(Rt), e.lookAt(Ut), zRl = Lt(zRl, ci, Math.min(1, J * 5)), e.rotateZ(zRl), te = Lt(te, zOnF() && Ot === "idle" ? 1 : 0, Math.min(1, J * 4)), e.fov = me.fov() + li - Re * 10, e.aspect = H.w / H.h, e.updateProjectionMatrix(), e.updateMatrixWorld(), zPu = H.h / (2 * Math.tan(e.fov * Math.PI / 360) * Math.max(0.1, e.position.distanceTo(gt.position))), zSr = 3 * gt.scale.x * zPu, zC.copy(gt.position).project(e), zSx = H.x + (zC.x + 1) / 2 * H.w, zSy = H.y + (1 - zC.y) / 2 * H.h, _.uniforms.uPx.value = H.h * i / (2 * Math.tan(e.fov * Math.PI / 360)), Vt += ye * J, _.uniforms.uOff.value = Vt % l, zPh = zPh.map((p2, q2) => (p2 + ye * J * zWv[q2]) % (Math.PI * 2)), n.uPh.value = zPh, _.uniforms.uStr.value = Math.min(2.2, ye * 0.028), _.uniforms.uPulse.value = 6 - at % 3.6 / 3.6 * 95, w.uniforms.uOff.value = Vt, n.uT.value = at, n.uBend.value = an, _.uniforms.uInk.value = ee ? 0 : 1, w.uniforms.uDark.value = ee, w.uniforms.uOn.value = n.uCalm.value * (0.32 + 0.45 * Math.max(zCur % 5 ? 0 : te, kt)) * (Ot === "intro" ? 0.75 : 1), w.uniforms.uStretch.value = 1 + kt * 1.8 + te;
    let Xs = Ot === "idle" && ne <= 0 && !Ee ? 0.12 : 1 + kt * 0.9;
    zTr = -1;
    {
      const u = zCom.material.uniforms.uCo;
      u.value = (u.value + J * (23 + 8 * te + 70 * zQs + 90 * zBv)) % 352;
      for (const m of [zFlu, zFast, zPsy, zPix]) m.material.uniforms.uCo.value = u.value;
      zPsy.material.uniforms.uPg.value = zPg;
      const is = (k2) => zCur === k2 || zTg === k2, qk = zQk(zCur) || zQk(zTg);
      zCom.visible = is(2);
      {
        const U2 = zCom.material.uniforms;
        if (is(2)) {
          const k2 = zCur === 2 ? ro(zLt / 6) : 0;
          zDoom.p += J * (1.5 + 1.9 * k2);
          zDoom.d += J * (15 + 11 * k2);
          const q2 = zDoom.p % 1;
          U2.uSc.value = (Math.floor(zDoom.p) + 1 - Math.pow(1 - q2, 3.2)) * 0.5;
          U2.uIg.value = zDoom.d;
          U2.uDo.value = k2;
        } else if (zDoom.p) {
          zDoom.p = zDoom.d = 0;
        }
      }
      zFlu.visible = is(4);
      zFast.visible = qk;
      zPsy.visible = is(1);
      zIce.visible = is(3);
      if (!is(3)) zIce.material.uniforms.uXo.value = 0;
      else {
        gt.updateMatrixWorld();
        const U2 = zIce.material.uniforms;
        U2.uXo.value += J * 30;
        U2.uA1.value.set(0, -2.6, 0).applyMatrix4(gt.matrixWorld);
        U2.uA2.value.set(0, 2.8, 0).applyMatrix4(gt.matrixWorld);
      }
      zPix.visible = is(7);
      n.uRim.value = zBq ? 0.12 : 1;
      zShade(at, an, is(7));
      zFloat(J, at, an);
      zReels(J, is(2));
      zRb.forEach((m, q2) => {
        const v = m.material.uniforms.uCo;
        v.value = (v.value + J * (q2 ? 44 : 27) * (1 + 1.6 * zQs)) % 352;
        m.visible = false;
      });
    }
    zGallery(J, at, an);
    zBtnMove(J, at, an);
    zStickers(J, at, an);
    zSolids(J, at, an);
    for (let ue of b) {
      ue.b += ye * J;
      ue.b > 0 && (ue.b -= 96);
      ue.z = zWarp(ue.b);
      {
        const f2 = zFc(), g = 1 + 0.75 * f2;
        ue.m.scale.set(zSz[0] * g * (1 + (1 - f2) * Math.min(1.8, ye * zMul(ue.b) * 0.02)), zSz[1] * g, 1);
      }
      let Mn = e.position.z - ue.z;
      ue.m.material.uniforms.op.value = (ue.i % 2 ? 1 - zFc() : 1) * ro((Mn - 0.3) / 0.8) * ro((72 - Mn) / 22), it(ue, at, an);
    }
    if (R.attributes.position.needsUpdate = true, _e.setScissorTest(false), _e.setClearColor(0, 0), _e.clear(), Ht.setTransform(1, 0, 0, 1, 0, 0), Ht.clearRect(0, 0, Ai.width, Ai.height), !Mt) return;
    let ss = vt - H.y - H.h;
    _e.setViewport(H.x, ss, H.w, H.h), _e.setScissor(H.x, ss, H.w, H.h), _e.setScissorTest(true), _e.setClearColor(723724, 1), zUni(at), zDraw(ss), Ht.save(), Ht.beginPath(), Ht.rect(H.x * i, H.y * i, H.w * i, H.h * i), Ht.clip(), M.set(Y.x, Y.y, -60).project(e);
    let qs = (H.x + (M.x + 1) / 2 * H.w) * i, Ys = (H.y + (1 - M.y) / 2 * H.h) * i;
    {
      const sp = ye * (1 + 1.4 * Math.max(zCe, zAr * zAr)), am = Math.min(0.1, Math.max(0, sp - 5) * 125e-5) * (zSlow > 0.03 ? 0 : 1), N2 = zSlow > 0.021 ? 4 : am > 0.05 ? 10 : 7;
      zAm = Lt(zAm, am, Math.min(1, J * 5));
      if (zAm > 6e-3) {
        M.set(e.position.x, e.position.y, -400).project(e);
        const bx = (H.x + (M.x + 1) / 2 * H.w) * i, by = (H.y + (1 - M.y) / 2 * H.h) * i, W0 = Ai.width, H0 = Ai.height;
        for (let k0 = 1; k0 < N2; k0++) {
          const sc = 1 + zAm * k0 / (N2 - 1);
          Ht.globalAlpha = 1 / (k0 + 1);
          Ht.drawImage(dg, bx * (1 - sc), by * (1 - sc), W0 * sc, H0 * sc);
        }
        Ht.globalAlpha = 1;
      }
    }
    ut(qs, Ys, (1 - 0.9 * Math.min(1, zFlr * 1.3)) * Math.max(Xn, zTg >= 0 && zBz ? Le(0.05, 0.45, zIn ? 1 : zTp) * 0.95 : 0) * (1 - (zTg >= 0 ? zPo : 0)), at, DIM[zCur].ink + (ee ? "73" : "cc"));
    if (zGl > 0.05) {
      const gx = Ai.width * 0.022 * zGl * (1 + 0.8 * Math.sin(at * 31)), gy = Ai.height * 6e-3 * zGl * Math.sin(at * 23);
      for (const [sg, cc] of [[-1, "#ff2b6b"], [1, "#19e3ff"]]) {
        Ht.save();
        Ht.translate(gx * sg, gy * sg);
        E(0.75, { l: cc, f: "rgba(0,0,0,0)", s: "rgba(0,0,0,0)" }, 2.2, yn);
        Ht.restore();
      }
    }
    if (zTg < 0) E(Ei, DIM[zCur], ee ? 2 : 2.6, yn);
    else if (zFade) {
      const A2 = DIM[zCur], B = DIM[zTg], m = zTp * zTp * (3 - 2 * zTp), mx = (q2) => {
        const a2 = zHex(A2[q2]), b0 = zHex(B[q2]);
        return `rgb(${a2.map((v, c) => Math.round(255 * (v + (b0[c] - v) * m))).join()})`;
      };
      E(Ei, { l: mx("l"), f: mx("f"), s: mx("s"), st: m < 0.5 ? A2.st : B.st }, 2.2, yn);
    } else {
      Ht.save();
      Ht.beginPath();
      Ht.rect(0, 0, Ai.width, Ai.height);
      zPath(at);
      Ht.clip("evenodd");
      E(Ei, DIM[zCur], 2.3, yn);
      Ht.restore();
      Ht.save();
      Ht.beginPath();
      zPath(at);
      Ht.clip();
      E(Ei, DIM[zTg], 2.3, yn);
      Ht.restore();
    }
    Ht.restore();
  }
  if (Vs) {
    Wn.classList.remove("introing"), zSet(0), zSr = 200;
    let D = () => {
      let J = so.getBoundingClientRect();
      if (H.x = J.left, H.y = J.top, H.w = J.width, H.h = J.height, b.forEach((q) => it(q, 0, 0.22)), R.attributes.position.needsUpdate = true, gt.position.set(...me.rest()), gt.scale.setScalar(0.25), e.position.set(...me.cam()), e.lookAt(...me.look()), M.set(0.12, -1, -0.6).normalize(), Z(M, -0.55), e.fov = me.fov(), e.aspect = H.w / H.h, e.updateProjectionMatrix(), _.uniforms.uPx.value = H.h * i / (2 * Math.tan(e.fov * Math.PI / 360)), n.uBend.value = 0.22, w.uniforms.uOn.value = 0.38, _e.setScissorTest(false), _e.setClearColor(0, 0), _e.clear(), Ht.setTransform(1, 0, 0, 1, 0, 0), Ht.clearRect(0, 0, Ai.width, Ai.height), H.y > vt || H.y + H.h < 0) return;
      let at = vt - H.y - H.h;
      _e.setViewport(H.x, at, H.w, H.h), _e.setScissor(H.x, at, H.w, H.h), _e.setScissorTest(true), _e.setClearColor(723724, 1), zUni(0), _e.clear(), _e.render(t, e), Ht.save(), Ht.beginPath(), Ht.rect(H.x * i, H.y * i, H.w * i, H.h * i), Ht.clip(), e.updateMatrixWorld(), E(1, DIM[0], 2, 1), Ht.restore();
    };
    D(), addEventListener("scroll", D, { passive: true }), addEventListener("resize", () => {
      wt(), D();
    });
    return;
  }
  requestAnimationFrame(ot);
}
