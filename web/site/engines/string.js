/* What the three studies share: the arrow, a thread laid through the page, and a string you can pull. */
export const K = (() => {
const $ = q => document.querySelector(q), $$ = q => [...document.querySelectorAll(q)], root = document.documentElement;
const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
const clamp = (v, a = 0, b = 1) => v < a ? a : v > b ? b : v, lerp = (a, b, t) => a + (b - a) * t, smooth = (t, a = 0, b = 1) => (t = clamp((t - a) / (b - a)), t * t * (3 - 2 * t));
const RED = '#D42A1E', INK = '#F1EFEA', BG = '#0B0B0C';
const s = { W: 0, H: 0, D: 1, slim: false, y: 0, t: 0, dt: .016, pin: 0, q: 0, vel: 0 };
const cb = $('#back'), cf = $('#front'), b = cb.getContext('2d'), f = cf.getContext('2d');

/* ---- the arrow: ten blocks ---- */
const BL = [[2,0],[2,1],[2,2],[0,3],[2,3],[4,3],[1,4],[2,4],[3,4],[2,5]];
const solid = BL => {
  const has = new Set(BL.map(p => p.join())), V = [], id = {}, F = [], E = {};
  const v = p => id[p] ??= V.push(p) - 1;
  const add = (n, t, ps) => { const o = { n, t, v: ps.map(v) }; o.k = o.v.map((a, i) => { const c = o.v[(i + 1) % 4]; return Math.min(a, c) + '_' + Math.max(a, c) }); o.k.forEach(k => (E[k] ??= []).push(o)); F.push(o) };
  for (const [a, c] of BL) { const l = a - 2.5, r = a - 1.5, t = 3 - c, u = 2 - c, z = .5;
    add([0,0,1], 4, [[l,u,z],[r,u,z],[r,t,z],[l,t,z]]); add([0,0,-1], 5, [[l,u,-z],[l,t,-z],[r,t,-z],[r,u,-z]]);
    has.has([a+1,c]+'') || add([1,0,0], 0, [[r,u,z],[r,u,-z],[r,t,-z],[r,t,z]]); has.has([a-1,c]+'') || add([-1,0,0], 1, [[l,u,-z],[l,u,z],[l,t,z],[l,t,-z]]);
    has.has([a,c-1]+'') || add([0,1,0], 2, [[l,t,z],[r,t,z],[r,t,-z],[l,t,-z]]); has.has([a,c+1]+'') || add([0,-1,0], 3, [[l,u,-z],[r,u,-z],[r,u,z],[l,u,z]]) }
  F.forEach(o => o.e = o.k.map(k => E[k].filter(g => g.t === o.t).length < 2));
  const real = [...new Set(F.flatMap(o => o.k.filter((k, i) => o.e[i])))].map(k => k.split('_').map(Number));
  return { V, F, real };
}, arrow = solid(BL), head = solid(BL.slice(2));
/* corners on screen. x,y: where it is held; hold 3 = by the tail, 0 = by the middle; ang: the way it points */
function pose(x, y, size, yaw, pitch, ang = Math.PI / 2, hold = 0, mesh = arrow) {
  const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch), ca = Math.cos(ang - Math.PI / 2), sa = Math.sin(ang - Math.PI / 2);
  return mesh.V.map(([px, py, pz]) => { const yy = py - hold, x1 = px * cy + pz * sy, z1 = pz * cy - px * sy, y2 = yy * cp - z1 * sp, z2 = yy * sp + z1 * cp, k = 15 / (15 - z2), u = x1 * k * size, w = -y2 * k * size; return [x + u * ca - w * sa, y + u * sa + w * ca, z2] });
}
/* left(key) says how much of an edge is still there: 1 all, 0 gone, or [from, to] */
function drawArrow(c, pt, o = {}) {
  const fill = o.fill ?? 1, inner = o.inner ?? 1, w = o.w ?? 1.9, vis = [], a0 = o.alpha ?? 1;
  for (const g of (o.mesh || arrow).F) { const [p, q, r, d] = g.v.map(i => pt[i]); if ((r[0] - p[0]) * (d[1] - q[1]) - (r[1] - p[1]) * (d[0] - q[0]) >= 0) { if (o.all) vis.push([-99 + p[2], g, 1]); continue } vis.push([p[2] + q[2] + r[2] + d[2], g]) }
  vis.sort((p, q) => p[0] - q[0]); c.lineCap = c.lineJoin = 'round';
  for (const [, g, behind] of vis) {
    if (!behind && fill > .01) { c.globalAlpha = fill * a0; c.beginPath(); g.v.forEach((i, k) => k ? c.lineTo(pt[i][0], pt[i][1]) : c.moveTo(pt[i][0], pt[i][1])); c.closePath(); c.fillStyle = g.t > 3 ? BG : '#2b2b2e'; c.fill() }
    c.strokeStyle = INK;
    for (let k = 0; k < 4; k++) { const real = g.e[k]; if (!real && (inner < .02 || behind)) continue; let m = 1; if (real && o.left) m = o.left(g.k[k]); if (!m) continue; let A = pt[g.v[k]], B = pt[g.v[(k + 1) % 4]];
      if (Array.isArray(m)) { if (g.v[k] > g.v[(k + 1) % 4]) [A, B] = [B, A]; const p = A, q = B; A = [lerp(p[0], q[0], m[0]), lerp(p[1], q[1], m[0])]; B = [lerp(p[0], q[0], m[1]), lerp(p[1], q[1], m[1])] }
      c.globalAlpha = (real ? (behind ? .34 : 1) : .45 * inner) * a0; c.lineWidth = real ? w : w * .5; c.beginPath(); c.moveTo(A[0], A[1]); c.lineTo(B[0], B[1]); c.stroke() } }
  c.globalAlpha = 1;
}
const rest = () => { const size = Math.min(s.H * .046, s.W * .062); return { x: s.W / 2, y: s.H * (s.slim ? .235 : .24), size, yaw: .52 + Math.sin(s.t * .8) * .09, pitch: .3 + Math.sin(s.t * .6) * .05 } };

/* ---- a thread through the page ----
   points: {x, y, s: how far you have scrolled when the end gets here (left out = shared out along the way), node: a place it is held} */
const T = { X: [], Y: [], n: 0, tip: 0, pts: [], nodes: [] };
const box = el => { const r = el.getBoundingClientRect(); return { x: r.left, y: r.top + scrollY, w: r.width, h: r.height } };
function lay(pts, straight) {
  const X = [], Y = [], P = i => pts[clamp(i, 0, pts.length - 1)];
  pts.forEach((p, i) => { p.i = X.length; if (i === pts.length - 1) { X.push(p.x); Y.push(p.y); return }
    let a = P(i - 1), c = P(i + 1), d = P(i + 2); if (i === 0) a = { x: 2 * p.x - c.x, y: 2 * p.y - c.y }; if (i === pts.length - 2) d = { x: 2 * c.x - p.x, y: 2 * c.y - p.y };
    const k = (u, v) => Math.max(1e-3, Math.sqrt(Math.hypot(u.x - v.x, u.y - v.y))), t1 = k(a, p), t2 = t1 + k(p, c), t3 = t2 + k(c, d), m = Math.max(1, Math.ceil(Math.hypot(c.x - p.x, c.y - p.y) / 4));
    for (let j = 0; j < m; j++) { if (straight) { X.push(lerp(p.x, c.x, j / m)); Y.push(lerp(p.y, c.y, j / m)); continue } const t = lerp(t1, t2, j / m), at = ax => { const A1 = (t1 - t) / t1 * a[ax] + t / t1 * p[ax], A2 = (t2 - t) / (t2 - t1) * p[ax] + (t - t1) / (t2 - t1) * c[ax], A3 = (t3 - t) / (t3 - t2) * c[ax] + (t - t2) / (t3 - t2) * d[ax], B1 = (t2 - t) / t2 * A1 + t / t2 * A2, B2 = (t3 - t) / (t3 - t1) * A2 + (t - t1) / (t3 - t1) * A3; return (t2 - t) / (t2 - t1) * B1 + (t - t1) / (t2 - t1) * B2 }; X.push(at('x')); Y.push(at('y')) } });
  const end = root.scrollHeight - s.H - 4; let known = pts.filter(p => p.s !== undefined), was = -1; known.forEach(p => { p.s = Math.min(end, Math.max(was + 4, p.s)); was = p.s });
  pts.forEach((p, i) => { if (p.s !== undefined) return; let a = i, c = i; while (pts[a].s === undefined || a === i) a--; while (pts[c].s === undefined || c === i) c++; p.s = lerp(pts[a].s, pts[c].s, (p.i - pts[a].i) / (pts[c].i - pts[a].i)) });
  Object.assign(T, { X, Y, n: X.length, pts, nodes: pts.filter((p, i) => p.node || i === 0 || i === pts.length - 1) }); T.tip = still ? T.n - 1 : Math.min(T.tip, T.n - 1);
}
const want = y => { const p = T.pts; if (y <= p[0].s) return 0; let i = 0; while (i < p.length - 1 && p[i + 1].s <= y) i++; const q = p[i + 1]; return q ? lerp(p[i].i, q.i, (y - p[i].s) / Math.max(.01, q.s - p[i].s)) : p[i].i };
/* where point i is on screen. The hero is held in place for the first s.pin of scrolling, so the part in the hero is held with it */
function at(i) { i = clamp(i, 0, T.n - 1); const k = i | 0, r = i - k, X = lerp(T.X[k], T.X[Math.min(T.n - 1, k + 1)], r), Y = lerp(T.Y[k], T.Y[Math.min(T.n - 1, k + 1)], r), h = Math.max(0, s.pin - s.y), g = h ? smooth((Y - s.pin - s.H * .9) / (s.H * .5)) : 1, d = bend(i); let p = [X + d[0], Y - s.y - h * (1 - g) + d[1]]; return T.mod ? T.mod(i, p) : p }
function stroke(c, a, z, o = {}) { c.beginPath(); let pen = 0; const st = o.step || 2; for (let i = a; ; i = Math.min(z, i + st)) { const p = at(i); if (p[1] > -260 && p[1] < s.H + 260) { pen ? c.lineTo(p[0], p[1]) : c.moveTo(p[0], p[1]); pen = 1 } else pen = 0; if (i >= z) break } c.lineCap = o.cap || 'round'; c.lineJoin = 'round'; c.strokeStyle = o.color || RED; c.lineWidth = o.w || (s.slim ? 2.2 : 2.6); c.globalAlpha = o.alpha ?? 1; c.stroke(); c.globalAlpha = 1 }

/* ---- pull it and it rings ---- */
let plucks = [], grab = null, lx = -1, ly = -1;
const spanAt = i => { let j = 0; const N = T.nodes; while (j < N.length - 2 && N[j + 1].i <= i) j++; return [N[j].i, Math.min(N[j + 1].i, T.tip)] };
function bend(i) { let x = 0, y = 0; if (grab && i > grab.a && i < grab.b) { const k = i < grab.i ? (i - grab.a) / (grab.i - grab.a) : (grab.b - i) / (grab.b - grab.i); x += grab.dx * k; y += grab.dy * k } for (const p of plucks) { if (i <= p.a || i >= p.b) continue; const u = (i - p.a) / (p.b - p.a); let v = 0; for (let k = 1; k < 7; k++) v += p.m[k] * Math.sin(k * Math.PI * u) * p.c[k]; x += p.dx * v; y += p.dy * v } return [x, y] }
function pluck(a, b, i, dx, dy, quiet) { const len = (b - a) * 4; if (len < 50) return; const g = clamp((i - a) / (b - a), .06, .94), m = [0]; for (let k = 1; k < 7; k++) m[k] = 2 * Math.sin(k * Math.PI * g) / (k * k * Math.PI * Math.PI * g * (1 - g)); plucks = plucks.slice(-8); plucks.push({ a, b, dx, dy, m, c: [0,1,1,1,1,1,1], t0: s.t, hz: clamp(4200 / len, 3, 11) }); if (!quiet) note(len, Math.hypot(dx, dy)) }
let ac, lastNote = 0; const wake = () => { const A = window.AudioContext || window.webkitAudioContext; if (!A) return; ac ??= new A(); ac.state === 'suspended' && ac.resume() }, bufs = {};
function note(len, force) { if (window.SND?.muted || !ac || ac.state !== 'running' || ac.currentTime - lastNote < .03) return; lastNote = ac.currentTime; const N = [110,130.81,146.83,164.81,196,220,261.63,293.66,329.63,392,440,523.25], hz = N[Math.round(clamp(1 - (len - 80) / 1300) * 11)];
  const buf = bufs[hz] ??= (() => { const n = Math.round(ac.sampleRate / hz), T = ac.sampleRate * 2 | 0, o = ac.createBuffer(1, T, ac.sampleRate), d = o.getChannelData(0), l = new Float32Array(n); let z = 0; for (let k = 0; k < n; k++) l[k] = z = z * .45 + (Math.random() * 2 - 1) * .55; for (let k = 0; k < T; k++) { const p = k % n; d[k] = l[p]; l[p] = (l[p] + l[(p + 1) % n]) * .49825 } return o })();
  const src = ac.createBufferSource(), g = ac.createGain(), lp = ac.createBiquadFilter(); src.buffer = buf; lp.type = 'lowpass'; lp.frequency.value = 900 + force * 60; g.gain.value = clamp(.1 + force / 150, .08, .5); src.connect(lp).connect(g).connect(ac.destination); src.start() }
const near = (x, y, r) => { let d0 = r * r, k = -1; for (let i = 0; i < T.tip; i += 2) { const Y = T.Y[i] - s.y; if (Y < -s.H || Y > 2 * s.H) continue; const p = at(i), d = (p[0] - x) ** 2 + (p[1] - y) ** 2; if (d < d0) d0 = d, k = i } return k };
addEventListener('pointerdown', e => { wake(); if (e.button > 0 || e.target.closest('a,button')) return; const i = near(e.clientX, e.clientY, e.pointerType === 'mouse' ? 18 : 26); if (i < 0) return; const [a, z] = spanAt(i); if (i <= a + 2 || i >= z - 2) return; if (e.pointerType !== 'mouse') return pluck(a, z, i, 0, 18); const p = at(i); grab = { a, b: z, i, dx: 0, dy: 0, x: p[0], y: p[1] }; root.classList.add('pull'); e.preventDefault() });
addEventListener('pointermove', e => { if (e.pointerType !== 'mouse') return; const x = e.clientX, y = e.clientY; if (grab) { let dx = x - grab.x, dy = y - grab.y; const l = Math.hypot(dx, dy), m = clamp((grab.b - grab.a) * .8, 30, 150), k = l > m ? m / l : 1; grab.dx = dx * k; grab.dy = dy * k }
  else if (lx >= 0) { const sp = Math.hypot(x - lx, y - ly), i = near(x, y, 12); root.classList.toggle('near', i >= 0 && !e.target.closest?.('a,button')); if (i >= 0 && sp > 7 && !plucks.some(p => i > p.a && i < p.b && s.t - p.t0 < .35)) { const [a, z] = spanAt(i); if (i > a + 3 && i < z - 3) pluck(a, z, i, clamp(x - lx, -16, 16), clamp(y - ly, -16, 16)) } } lx = x; ly = y });
const let_go = () => { if (!grab) return; const g = grab; grab = null; root.classList.remove('pull'); pluck(g.a, g.b, g.i, g.dx, g.dy) }; addEventListener('pointerup', let_go); addEventListener('pointercancel', let_go); addEventListener('blur', let_go);

/* ---- the walls: rings of dots, long lines, a few red ones ---- */
function rails(cx, cy, alpha, R) { const c = b; c.lineCap = 'butt'; for (let k = 0; k < 16; k++) { const a = k / 16 * 6.2832 + .12, z0 = .34, z1 = 9, x0 = Math.cos(a) * R, y0 = Math.sin(a) * R; c.globalAlpha = alpha * .17; c.strokeStyle = INK; c.lineWidth = 1; c.beginPath(); c.moveTo(cx + x0 / z0, cy + y0 / z0); c.lineTo(cx + x0 / z1, cy + y0 / z1); c.stroke();
    if (k % 3 === 1) { const z = 6.5 - ((s.t * 1.1 + k * 1.37) % 6), e = z + .55; if (z > .3) { c.globalAlpha = alpha * .5 * clamp((6 - z) / 2); c.strokeStyle = RED; const a2 = a + .2, x = Math.cos(a2) * R, y = Math.sin(a2) * R; c.lineWidth = clamp(7 / z, 1, 12); c.beginPath(); c.moveTo(cx + x / z, cy + y / z); c.lineTo(cx + x / e, cy + y / e); c.stroke() } } } c.globalAlpha = 1 }
function rings(cx, cy, R0, flow) { const c = b, n = s.slim ? 40 : 60; for (let j = 0; j < 36; j++) { const z = .32 + ((j * .25 - flow) % 9 + 9) % 9, R = R0 / z; if (R > s.W * .75) continue; const al = clamp((9 - z) / 4) * clamp((z - .3) * 5), sz = clamp(2.7 / z, 1, 6.5), id = Math.floor((j * .25 - flow) / 9); if (z > 2.2) { c.globalAlpha = al * .16; c.strokeStyle = INK; c.lineWidth = 1; c.beginPath(); c.arc(cx, cy, R, 0, 7); c.stroke() }
    c.globalAlpha = al * .9; for (let i = 0; i < n; i++) { const a = i / n * 6.2832, red = (i * 7 + j * 13 + 97 * id * id) % 53 === 0; c.fillStyle = red ? RED : INK; const m = red ? sz * 1.8 : sz; c.beginPath(); m > 2.4 ? c.arc(cx + Math.cos(a) * R, cy + Math.sin(a) * R, m / 2, 0, 7) : c.rect(cx + Math.cos(a) * R - m / 2, cy + Math.sin(a) * R - m / 2, m, m); c.fill() } } c.globalAlpha = 1 }
/* thin the hero out towards its foot, and keep it off the words */
function melt(top, soft = .36) { const c = b, foot = top + s.H; if (foot < s.H * 1.02) { const g = c.createLinearGradient(0, foot - s.H * soft, 0, foot); g.addColorStop(0, '#0000'); g.addColorStop(.5, '#0008'); g.addColorStop(1, '#000'); c.globalCompositeOperation = 'destination-out'; c.fillStyle = g; c.fillRect(0, foot - s.H * soft, s.W, s.H * soft + 2); c.globalCompositeOperation = 'source-over'; if (foot < s.H) c.clearRect(0, foot, s.W, s.H - foot) } }
function shade(top, a = 1) { const c = b, r = Math.min(s.W * .56, s.H * .5), y = top + s.H * .6; c.save(); c.translate(s.W / 2, y); c.scale(1, .5); const g = c.createRadialGradient(0, 0, r * .15, 0, 0, r); g.addColorStop(0, `rgba(11,11,12,${.8 * a})`); g.addColorStop(1, 'rgba(11,11,12,0)'); c.fillStyle = g; c.fillRect(-r, -r, 2 * r, 2 * r); c.restore() }

function run(build, draw) {
  const size = () => { s.W = root.clientWidth; s.H = innerHeight; s.slim = s.W < 760; s.D = Math.min(devicePixelRatio || 1, 2); for (const c of [cb, cf]) { c.width = s.W * s.D; c.height = s.H * s.D; c.style.width = s.W + 'px'; c.style.height = s.H + 'px' } const h = box($('#hero')); s.pin = still ? 0 : Math.max(0, h.h - s.H); s.y = scrollY; build() };
  let last = 0, tm, warm = 0; const later = () => { clearTimeout(tm); tm = setTimeout(size, 100) };
  size(); T.tip = still ? T.n - 1 : want(scrollY); s.q = clamp(scrollY / (s.pin || 1)); addEventListener('resize', later); document.fonts?.ready.then(later); addEventListener('load', later);
  (function frame(now) { requestAnimationFrame(frame); if (document.hidden || (window.stashCovered && !window.stashLift && warm > 2)) return; warm++; s.dt = clamp((now - last) / 1000 || .016, .001, .05); last = now; s.t = now / 1000; s.y = clamp(scrollY, 0, 1e9);
    const e = 1 - Math.exp(-s.dt * 9), was = T.tip; s.q = still ? 0 : lerp(s.q, clamp(s.y / (s.pin || 1)), e); T.tip = still ? T.n - 1 : lerp(T.tip, want(s.y), e); s.vel = lerp(s.vel, (T.tip - was) * 4 / s.dt, .15);
    plucks = plucks.filter(p => s.t - p.t0 < 3); for (const p of plucks) for (let k = 1; k < 7; k++) p.c[k] = Math.cos(6.2832 * p.hz * k * (s.t - p.t0)) * Math.exp(-(1.2 + .55 * k) * (s.t - p.t0));
    for (const c of [b, f]) { c.setTransform(s.D, 0, 0, s.D, 0, 0); c.clearRect(0, 0, s.W, s.H) } s.top = Math.min(0, s.pin - s.y); draw() })(0);
}
return { note, wake, head, $, $$, s, T, b, f, clamp, lerp, smooth, RED, INK, BG, arrow, pose, drawArrow, rest, box, lay, at, stroke, pluck, spanAt, rails, rings, melt, shade, run, still, root };
})();
