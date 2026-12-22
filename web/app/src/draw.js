// Everything drawn on canvas: Home's dots and arrow, the first-run coin and link wall, and the empty glyphs.
// One loop draws every canvas that is on the page; it stops when there are none, and browsers pause it when hidden.
import { reduced, sm, mix } from './util.js';

export const ARW = [[2, 0], [2, 1], [2, 2], [0, 3], [2, 3], [4, 3], [1, 4], [2, 4], [3, 4], [2, 5]];
const TEAL = { on: [150, 242, 228], f: [26, 150, 138] };
/** The phone's Material colours in place of teal: `on` lit, `f` at rest, both #rrggbb. */
export function tint(on, f) {
  const rgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
  TEAL.on = rgb(on); TEAL.f = rgb(f); document.documentElement.style.setProperty('--ac', on);
}
const clamp = (v, a = 0, b = 1) => Math.max(a, Math.min(b, v)), lerp = (a, b, k) => a + (b - a) * k;

const all = new Map();
let going = false;
/** `fn(ctx, width, height, seconds)` draws one frame, in CSS px. Under reduced motion it is drawn once per size. */
export function paint(cv, fn) {
  all.set(cv, { fn, t0: performance.now(), size: '' });
  if (!going) { going = true; requestAnimationFrame(loop) }
}
/** Under reduced motion nothing is redrawn until asked: call this when what a canvas shows has changed. */
export const redraw = cv => { const p = all.get(cv); if (p) p.size = '' };
function loop(now) {
  const still = reduced();
  for (const [cv, p] of all) {
    if (!cv.isConnected) { all.delete(cv); continue }
    const W = cv.clientWidth, H = cv.clientHeight, d = Math.min(2, devicePixelRatio || 1); if (!W || !H) continue;
    if (still && p.size === W + 'x' + H) continue;
    p.size = W + 'x' + H;
    if (cv.width !== Math.round(W * d) || cv.height !== Math.round(H * d)) { cv.width = Math.round(W * d); cv.height = Math.round(H * d) }
    const x = cv.getContext('2d'); x.setTransform(d, 0, 0, d, 0, 0); x.clearRect(0, 0, W, H); x.globalAlpha = 1;
    p.fn(x, W, H, still ? 1e4 : Math.max(0, (now - p.t0) / 1000));
  }
  if (!all.size) { going = false; return }
  if (still) setTimeout(() => requestAnimationFrame(loop), 200); else requestAnimationFrame(loop);
}
const square = (x, a, b, s, r = s * .2) => { x.beginPath(); x.roundRect(a, b, s, s, Math.max(0, Math.min(r, s / 2))); x.fill() };
const dot = (x, a, b, r) => { x.beginPath(); x.arc(a, b, r, 0, 6.283); x.fill() };

/* ---------- Home ---------- */
/** The run-down: a lit head, 2 to 3 squares of trail, a 1.15 pop, one lap every 2.222 s. */
function runOn(r, k) {
  if (k <= 0 || reduced()) return { L: 1, S: 1 };
  const u = ((((k * .45 - r * .09 + .3) % 1) + 1) % 1) - .15, eob = v => 1 + 2.2 * (v - 1) ** 3 + 1.2 * (v - 1) ** 2;
  const L = u < -.06 ? 0 : Math.max(0, u < 0 ? 1 + u / .06 : 1 - u / .25), w = sm(0, .9, k);
  return { L: 1 + (L - 1) * w, S: 1 + .15 * (u < 0 ? eob(L) : L) * w };
}
// The ripple: a wave leaves each time the light reaches the tip, every 2 laps, and lives 3.8 s.
const LAP = 1 / .45, TIP = .3 / .45;
function waves(t) {
  const l = []; if (reduced()) return l;
  for (let b = Math.floor((t - TIP) / (2 * LAP)); b >= 0; b--) { const k = (t - TIP - b * 2 * LAP) / 3.8; if (k >= 1) break; l.push([460 * (1 - (1 - k) ** 1.6), sm(0, .12, k) * (1 - k) ** 1.3 * .47]) }
  return l;
}
const wave = (d, l) => { let g = 0; for (const [at, amp] of l) { const e = d > at ? 52 : 78; g = Math.max(g, amp * Math.exp(-((d - at) ** 2) / (2 * e * e))) } return g };

/** g: cx, cy (the arrow's centre), R (dots' reach), k (arrow size), start ('bloom' or 'idle'), from (the coin it grows out of). */
export function homeDots(x, W, H, t, g) {
  const P = 16, cell = P * .95 * (g.k || 1), { cx, cy, R, from } = g, D = .78, B = g.start === 'bloom' && !reduced() ? 1.8 : 0, ti = t - B;
  const now = waves(from ? ti + .6 : ti), rest = reduced() ? .4 : .1, D1 = R * 1.35, n = Math.ceil(D1 / P), soft = 52, near = cell * .42 + 2;
  for (let gx = -n; gx <= n; gx++) for (let gy = -n; gy <= n; gy++) {
    if (Math.hypot(gx, gy) * P < cell * 4.5 && ARW.some(([c, r]) => Math.abs((c - 2) * cell - gx * P) < near && Math.abs((r - 2.5) * cell - (gy + .5) * P) < near)) continue;
    const px = cx + gx * P, py = cy + (gy + .5) * P; if (px < 0 || py < 0 || px > W || py > H) continue;
    const d = Math.hypot(gx, gy + .5) * P; if (d > D1) continue; // a soft disc: the wave dissolves at its edge, never the page's
    let mask = 1 - sm(R * .35, R, d), glow = 0;
    if (ti < 0) { const w = Math.max(0, t - (from ? D * .5 : 0)) * 230 - soft; mask *= 1 - sm(w - 30 - soft * 2, w + soft * .5, d); glow = w > -soft ? Math.exp(-((d - w) ** 2) / (2 * soft * soft)) * (1 - sm(.7, 1.8, t)) * sm(0, .4, t) * .47 : 0 }
    else glow = wave(d, now);
    glow *= 1 - sm(R * .45, D1, d);
    const a = Math.min(1, mask * rest + glow); if (a <= .02) continue;
    x.globalAlpha = a; x.fillStyle = `rgb(${mix(TEAL.f, TEAL.on, clamp(glow * 1.3))})`; dot(x, px, py, 1.5 * (1 + glow * .5));
  }
  const hk = from && !reduced() ? sm(0, D, t) : 1;
  if (hk < 1) { const k = sm(0, .8, t / D); x.globalAlpha = 1 - sm(.45, 1, t / D); x.fillStyle = '#1e1e1e'; dot(x, lerp(from.x, cx, hk), lerp(from.y, cy, hk), lerp(from.r, Math.hypot(W, H), k * k)) }
  const ax = from ? lerp(from.x, cx, hk) : cx, ay = from ? lerp(from.y, cy, hk) : cy, c2 = from ? lerp(from.cell, cell, hk) : cell, ang = from ? lerp(from.ang, 0, hk) : 0, co = Math.cos(ang), si = Math.sin(ang);
  for (const [c, r] of ARW) {
    const m = Math.hypot(c - 2, r - 2.5), born = ti < 0 && !from ? sm(m * .16, m * .16 + .45, t) : 1; if (born <= 0) continue;
    const at = from ? ti + .6 : ti, { L, S } = runOn(r, at), idle = sm(0, .9, at), on = born * (1 - .55 * idle * (1 - L)), s = c2 * (.34 + .4 * born) * lerp(1, (.7 + .3 * L) * S, idle), dx = (c - 2) * c2, dy = (r - 2.5) * c2;
    x.save(); x.translate(ax + dx * co - dy * si, ay + dx * si + dy * co); x.rotate(ang); x.globalAlpha = Math.max(.35 * Math.min(1, on * 4), on);
    x.fillStyle = `rgb(${from ? mix([242, 242, 240], mix(TEAL.f, TEAL.on, on), sm(.2, 1, hk)) : mix(TEAL.f, TEAL.on, on)})`; square(x, -s / 2, -s / 2, s); x.restore();
  }
  x.globalAlpha = 1;
}

/* ---------- first run: the coin ---------- */
const trail = head => r => { const d = head - r; return d < -.5 ? 0 : d < 0 ? 1 + d * 2 : Math.exp(-d * .75) };
export const TURN = 820;
/** The arrow's angle: right on the first page, down after the turn. The light leads and the arrow follows with a bounce. */
export function turnAngle(u, step) {
  const R = -Math.PI / 2; if (u == null) return step === 1 ? R : 0;
  const v = clamp((u - .07) / .93);
  return R * Math.exp(-4.5 * v) * Math.cos(v * 2.5 * Math.PI);
}
/** A point on the circle, u running clockwise from the top. */
const rim = (r, u) => [Math.sin(u * 2 * Math.PI) * r, -Math.cos(u * 2 * Math.PI) * r];
function streak(x, r, k) { // from the arrow's tip (right) down the edge to the bottom
  const from = .25, span = .25, L = .16, glow = .8, head = k * (span + L), n = 54;
  x.strokeStyle = '#fff'; x.lineCap = 'round';
  for (const [wd, al] of [[9, .1 * glow], [4.5, .22 * glow], [1.8, 1]]) for (let i = 0; i < n; i++) {
    const p0 = head - L * (i / n), p1 = head - L * ((i + 1.4) / n); if (p0 < 0 || p1 > span) continue;
    x.globalAlpha = clamp((1 - i / n) ** 1.6 * al); x.lineWidth = wd; x.beginPath(); x.moveTo(...rim(r, from + Math.min(p0, span))); x.lineTo(...rim(r, from + clamp(p1, 0, span))); x.stroke();
  }
  x.globalAlpha = 1;
}
/** c: d (diameter), ang (arrow angle), turn (0..1 while turning, else null), press (0..1 just after a tap, else null). */
export function coin(x, cx, cy, t, c) {
  const { d, ang, turn = null, press = null } = c, cell = d * .092, lit = turn != null || reduced() ? () => 0 : trail((t * 4.6) % 11);
  x.save(); x.translate(cx, cy);
  if (press != null) { const p = 1 - .07 * Math.sin(clamp(press) * Math.PI); x.scale(p, p) }
  x.fillStyle = '#1e1e1e'; dot(x, 0, 0, d / 2);
  const co = Math.cos(ang), si = Math.sin(ang);
  for (const [gc, gr] of ARW) {
    const dx = (gc - 2) * cell, dy = (gr - 2.5) * cell, b = lit(gr), q = cell * .8 * (1 + .14 * b);
    x.save(); x.translate(dx * co - dy * si, dx * si + dy * co); x.rotate(ang);
    if (b > .3) { x.globalAlpha = b * .16; x.fillStyle = '#fff'; square(x, -q * .85, -q * .85, q * 1.7, q * .5) }
    x.globalAlpha = 1; x.fillStyle = `rgb(${turn != null ? [255, 255, 255] : mix([172, 172, 170], [255, 255, 255], b)})`; square(x, -q / 2, -q / 2, q, q * .16); x.restore();
  }
  if (turn != null && turn < .62 && !reduced()) streak(x, d / 2, 1 - (1 - turn / .62) ** 1.7);
  x.restore(); x.globalAlpha = 1;
}

/* ---------- first run: the link wall (bgSize 63, bgDim 13) and its vignette ---------- */
const LINKS = ['youtube.com/watch?v=dQw4w9WgXcQ', 'instagram.com/reel/C1x2y3', 'x.com/i/status/1820', 'soundcloud.com/night-drive/side-b', 'reddit.com/r/earthporn', 'vimeo.com/76979871', 'archive.org/details/tour', 'open the original upload', 'tiktok.com/@coast/video/72', 'pinterest.com/pin/5518'];
const rnd = i => { const v = Math.sin(i * 127.1 + 11.7) * 43758.5453; return v - Math.floor(v) };
export function linkWall(x, W, H, t) {
  const lh = 34 * 63 / 50; x.font = `500 ${Math.round(lh * .42)}px "Geist Mono", monospace`; x.textBaseline = 'middle';
  for (let i = 0, y = lh / 2; y < H + lh; y += lh, i++) {
    const s = [0, 1, 2].map(j => LINKS[(i * 3 + j) % LINKS.length]).join('     ') + '     ', w = x.measureText(s).width, o = (t * (7 + rnd(i) * 9)) % w, off = i % 2 ? -o : o - w, gx = ((t * 60 + i * 70) % (W * 3)) - W, g = x.createLinearGradient(gx - 130, 0, gx + 130, 0);
    g.addColorStop(0, '#333332'); g.addColorStop(.5, '#a9a9a5'); g.addColorStop(1, '#333332'); x.fillStyle = g; for (let q = off; q < W; q += w) x.fillText(s, q, y);
  }
}
const PAGE = '14,14,14';
const fade = (x, W, H, g, stops) => { for (const [p, a] of stops) g.addColorStop(clamp(p), `rgba(${PAGE},${a})`); x.fillStyle = g; x.fillRect(0, 0, W, H) };
/** Portrait: dark from below (vDark 100, vStart 51, vSoft 36, vCurve 26) and a shade behind the name. */
export function shadePortrait(x, W, H) {
  const y0 = H * .51, y1 = H * .87, R = lerp(5000, H * .7, .26 ** .35);
  fade(x, W, H, x.createRadialGradient(W / 2, y0 - R, R, W / 2, y0 - R, R + (y1 - y0)), [0, 1, 2, 3, 4, 5, 6, 7, 8].map(i => [i / 8, sm(0, 1, i / 8)]));
  fade(x, W, H, x.createLinearGradient(0, H * .08, 0, H * .42), [[0, .9], [.5, .86], [1, 0]]);
  x.fillStyle = `rgba(${PAGE},.13)`; x.fillRect(0, 0, W, H);
}
/** Landscape: dark from below and behind the name and arrow, which span a..b. */
export function shadeLandscape(x, W, H, a, b) {
  fade(x, W, H, x.createLinearGradient(0, H * .51, 0, H * .87), [[0, 0], [.5, .5], [1, 1]]);
  fade(x, W, H, x.createLinearGradient(0, 0, W, 0), [[(a - 120) / W, 0], [(a - 6) / W, .93], [(b + 6) / W, .93], [(b + 120) / W, 0]]);
  x.fillStyle = `rgba(${PAGE},.13)`; x.fillRect(0, 0, W, H);
}

/* ---------- empty Queue ("Tea break") and Vault ("Someone inside") ---------- */
const saw = (t, n) => ((t % n) + n) % n;
const stops = (t, l, hold, go) => { const n = l.length, u = saw(t / (hold + go), n), i = Math.floor(u); return l[i] + (l[(i + 1) % n] - l[i]) * sm(hold / (hold + go), 1, u - i) };
const inFolder = (c, r) => (r === 1 && c > 0 && c < 6) || (r > 1 && r < 9 && !(r === 8 && (c === 0 || c === 12)) && !(r === 2 && c === 12));
const GLYPHS = {
  tea: (c, r, t) => { if (r === 4 && c > 1 && c < 10) return .9; if ((c === 2 || c === 9) && r > 4 && r < 8) return .7; if (r === 8 && c > 2 && c < 9) return .7; if ((r === 5 || r === 7) && c === 10 || (r === 6 && c === 11)) return .5; if (r < 3) for (const s of [4, 7]) if (c === s + Math.round(.7 * Math.sin(r * 1.5 + t * 2 + s))) return (.25 + .35 * (r / 2)) * (.7 + .3 * Math.sin(t * 1.3 + s)); return 0 },
  peek: (c, r, t) => { if (!inFolder(c, r)) return 0; const x = Math.round(stops(t, [0, -2, -2, 0, 2, 2], .7, .16)), e = c - x, eye = (e === 4 || e === 8) && (saw(t, 3.4) > 3.24 ? r === 5 : r === 4 || r === 5); return eye ? 1 : .22 },
};
export function glyph(x, W, H, t, kind) {
  const P = W / 14, fn = GLYPHS[kind]; t = reduced() ? 1.9 : t * .95;
  for (let c = 0; c < 13; c++) for (let r = 0; r < 9; r++) {
    const v = clamp(fn(c, r, t)), px = (c + 1) * P, py = (r + 1) * P, edge = 1 - sm(.55, 1.05, Math.hypot((c - 6) / 6.5, (r - 4) / 4.6));
    if (v < .06) { x.globalAlpha = .1 + .9 * edge; x.fillStyle = '#2e2e2d'; dot(x, px, py, P * .085); continue }
    const s = P * (.3 + .46 * v); x.globalAlpha = .35 + .65 * v; x.fillStyle = `rgb(${mix([104, 104, 102], [226, 226, 222], v)})`; square(x, px - s / 2, py - s / 2, s);
  }
  x.globalAlpha = 1;
}
export const EMPTY = {
  queue: ['tea', 'Nothing in the queue', 'Paste a link on Home and it shows up here.'],
  vault: ['peek', 'Nothing stashed yet', 'What you stash lands here, sorted by your rules.'],
  folder: ['peek', 'Nothing in this folder', 'What you stash into it shows up here.'],
};
export const emptyHTML = k => `<canvas class="gly" aria-hidden="true"></canvas><b>${EMPTY[k][1]}</b><span>${EMPTY[k][2]}</span>`;
export const emptyStart = (el, k) => { const c = el.querySelector('canvas.gly'); if (c) paint(c, (x, W, H, t) => glyph(x, W, H, t, EMPTY[k][0])) };
