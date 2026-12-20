// Onboarding: the artifact "stash: Onboarding v2", locked spec (version 1797747869-3dd6).
// Wall version c with grid backdrop at 65%, vignette 90/70/50 softness 45, disc on 2+, no shadow, no edge blur,
// text patches on, icon is the button on slide 1 only, run-down 100%, Get Started 17 px, white button, Bar,
// Pair folder choice, Chips with a check once granted, Done = Settle. Landscape A, wide: centred stack, 420 px.
// The drawing code (wall, icon, run-down, Done) is the artifact's own, unchanged.
const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches
const clamp = (v, a = 0, b = 1) => v < a ? a : v > b ? b : v
const hash = (x, y) => { const s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return s - Math.floor(s) }
let PW = 360
// halftone: dot size follows darkness, on a grid turned by `angle`
function halftone(ctx, w, h, lum, o = {}) {
  const step = o.step || 8, a = o.angle ?? .26, ca = Math.cos(a), sa = Math.sin(a), max = step * (o.max ?? .48)
  ctx.fillStyle = o.ink || '#9a9a96'
  const R = Math.hypot(w, h)
  ctx.beginPath()
  for (let v = -R; v < R; v += step) for (let u = -R; u < R; u += step) {
    const x = w / 2 + u * ca - v * sa, y = h / 2 + u * sa + v * ca
    if (x < -step || y < -step || x > w + step || y > h + step) continue
    const r = max * Math.sqrt(clamp(lum(x / w, y / h)))
    if (r < .35) continue
    ctx.moveTo(x + r, y); ctx.arc(x, y, r, 0, 6.2832)
  }
  ctx.fill()
}
function dots(ctx, cols, rows, pitch, on, o = {}) {
  const r = pitch * (o.r ?? .36)
  ctx.fillStyle = o.off || '#222'
  ctx.beginPath(); for (let y = 0; y < rows; y++) for (let x = 0; x < cols; x++) if (!on(x, y)) { const cx = (x + .5) * pitch, cy = (y + .5) * pitch; ctx.moveTo(cx + r, cy); ctx.arc(cx, cy, r, 0, 6.2832) } ctx.fill()
  ctx.fillStyle = o.ink || '#9a9a96'
  ctx.beginPath(); for (let y = 0; y < rows; y++) for (let x = 0; x < cols; x++) if (on(x, y)) { const cx = (x + .5) * pitch, cy = (y + .5) * pitch; ctx.moveTo(cx + r, cy); ctx.arc(cx, cy, r, 0, 6.2832) } ctx.fill()
}
const FIELDS = {
  sphere: (u, v) => { const x = (u - .5) * 2.2, y = (v - .5) * 2.2, d = x * x + y * y; if (d > 1) return 0; const z = Math.sqrt(1 - d), l = clamp(x * -.5 + y * -.55 + z * .67); return clamp(1.05 - l * 1.1) },
  moon: (u, v, t = 0) => { const dx = u - .62, dy = v - .38, d = Math.hypot(dx, dy * 1.2); const disc = d < .2 ? .15 + d * 1.2 : 1; const water = v > .62 ? .55 + .3 * Math.sin(u * 40 + v * 90 + t * 2) * Math.min(1, (v - .62) * 6) - .5 * Math.exp(-Math.abs(u - .62) * 12) : .9 - v * .4; return clamp(Math.min(disc, water)) },
  blob: (u, v, t = 0, s = 0) => { const x = u - .5, y = v - .5; const r = .34 + .04 * Math.sin(Math.atan2(y, x) * 3 + t + s) + .03 * Math.sin(Math.atan2(y, x) * 5 - t * .7); const d = Math.hypot(x, y) / r; return d > 1 ? 0 : clamp(1 - d * d * .9) },
}
const KINDS = ['photo', 'clip', 'song', 'post', 'gif', 'photo', 'clip', 'photo']
const HANDLES = ['@field.notes', '@night.walks', '@slow.kitchen', '@tape.loops', '@after.hours', '@paper.planes', '@low.tide', '@small.rooms', '@far.out', '@grain.club', '@quiet.mode', '@open.road', '@salt.air', '@back.alley', '@soft.static', '@lamp.light', '@minor.keys']
const POSTS = ['Saving this before it disappears again.', 'The original upload is gone. Someone please have a copy.', 'Recipe I keep losing every winter.', 'Live set from last night, full version.', 'This thread is the best explainer I have read.', 'Bookmarks are not a backup.', 'Found the old demo on a dead forum.', 'Ten tabs, one idea. Keeping it here.']
const TYPE = { photo: 'photo', clip: 'video', song: 'audio', post: 'post', gif: 'photo' }
const fields = [
  (u, v, t) => FIELDS.moon(u, v, t),
  (u, v) => FIELDS.sphere(u, v),
  (u, v, t) => FIELDS.blob(u, v, t, 2),
  (u, v) => clamp(.25 + .5 * Math.sin(u * 7 + Math.sin(v * 5) * 1.6) * Math.cos(v * 4) + v * .3),
  (u, v) => { const d = Math.hypot(u - .5, v - .7); return clamp(v > .62 ? .85 - d : .2 + (1 - v) * .35 + (Math.abs(u - .3) < .05 && v > .35 ? .6 : 0)) },
  (u, v) => clamp(Math.abs(Math.sin((u + v * .6) * 9)) * .7 * (1 - v * .4)),
]
let K = 1 // device pixels per CSS px of the phone's own coordinate space
function makeCard(i, w) {
  const kind = KINDS[i % KINDS.length], el = document.createElement('article'), c = document.createElement('canvas')
  const r = kind === 'photo' ? (i % 3 ? 1.25 : .8) : kind === 'clip' ? .62 : kind === 'gif' ? 1 : kind === 'song' ? .5 : .4
  const h = Math.round(w * r)
  el.className = 'card'
  const tag = { clip: 'Clip · ' + (1 + i % 9) + ':' + String(10 + (i * 7) % 49), song: 'Song', gif: 'Reel', photo: 'Photo' }[kind]
  const meta = `<div class="meta"><b>${HANDLES[(i * 5) % HANDLES.length]}</b><span>${TYPE[kind]}</span></div>`
  if (kind === 'post') { el.innerHTML = `<p class="post">${POSTS[(i * 3) % POSTS.length]}</p>` + meta; return el }
  c.style.width = w + 'px'; c.style.height = h + 'px'
  c.width = Math.round(w * K); c.height = Math.round(h * K)
  const x = c.getContext('2d'); x.setTransform(K, 0, 0, K, 0, 0)
  if (kind === 'song') {
    const cols = Math.floor(w / 7), rows = Math.floor(h / 7)
    dots(x, cols, rows, 7, (cx, y) => { const a = Math.abs(Math.sin(cx * .45 + i) * Math.cos(cx * .13 + i * 2)) * rows * .9; return Math.abs(y - rows / 2) < a / 2 }, { off: '#1e1e1e', r: .34 })
  } else if (kind === 'gif') {
    const b = 10, cols = Math.ceil(w / b), rows = Math.ceil(h / b)
    for (let y = 0; y < rows; y++) for (let cx = 0; cx < cols; cx++) { const v = hash(cx + i * 3, y) * .5 + .5 * Math.sin((cx + y) * .5 + i); if (v > .55) { x.fillStyle = v > .85 ? '#a4a4a0' : '#3a3a38'; x.fillRect(cx * b, y * b, b - 1, b - 1) } }
  } else {
    halftone(x, w, h, (u, v) => fields[i % fields.length](u, v, i), { step: 6.5, angle: .26 + (i % 3) * .2, ink: '#86867f' })
    if (kind === 'clip') { x.fillStyle = 'rgba(17,17,17,.75)'; x.beginPath(); x.arc(w / 2, h / 2, 20, 0, 6.2832); x.fill(); x.fillStyle = '#f2f2f0'; x.beginPath(); x.moveTo(w / 2 - 6, h / 2 - 9); x.lineTo(w / 2 + 10, h / 2); x.lineTo(w / 2 - 6, h / 2 + 9); x.fill() }
  }
  el.appendChild(c); el.insertAdjacentHTML('beforeend', `<span class="tag">${tag}</span>` + meta); return el
}
// a = F07 as-is (2 cols, gap 14, same speeds); b = fewer, larger, more space; c = slower + whole-grid drift
const ITS = {
  a: { n: 2, w: 159, gap: 14, pad: 14, sp: 1, drift: 0, note: 'F07 as-is, two columns drifting up and down at the original speed, just dimmed.' },
  b: { n: 2, w: 230, gap: 34, pad: 34, sp: 1, drift: 0, note: 'Fewer, larger windows with wide spacing. The grid runs off both edges so only a few windows show at once.' },
  c: { n: 2, w: 179, gap: 14, pad: 14, sp: .45, drift: 1, note: 'Slower artworks, and the whole grid also sways gently side to side and up and down.' },
}


/* ---- home geometry, same formula as home.html (Halo, halo -72) ---- */
const ARW = [[2,0],[2,1],[2,2],[0,3],[2,3],[4,3],[1,4],[2,4],[3,4],[2,5]] // home.html's 5 x 6 dot arrow
const COLT = { on: [150, 242, 228], f: [26, 150, 138] }, MONO = { on: [242, 242, 240], f: [170, 170, 168] }  // resting squares sit at about 70%
const PA = 16.5, SA = 11 // same footprint as before with smaller squares
const glow = (x, kc, k, L) => { x.shadowColor = `rgba(255,255,255,${(.12 + .5 * L) * (1 - kc)})`; x.shadowBlur = (2 + 8 * L) * k }
let CY = 305
function layout() {
  const ph = $('phone'), pr = ph.getBoundingClientRect(), sr = $('stage').getBoundingClientRect()
  const c0 = (sr.top - pr.top) / S, Ht = sr.height / S
  const rows = Math.floor(Ht / P), oy = (Ht - (rows - 1) * P) / 2
  const ar = Math.round((PH / 2 - c0 - 75 - oy) / P) + Math.round(-72 / P)
  CY = c0 + oy + (ar + 2.5) * P
  if (st.dev === 'land') CY = st.land === 'b' ? 160 : 116 // short frame: the formula would crowd the icon against the top edge
  ph.style.setProperty('--cy', CY); ph.style.setProperty('--a3', CY); ph.style.setProperty('--a2', st.dev === 'land' ? CY : CY + 40)
  $('wm4').style.top = (CY + 75.6) + 'px'
  const fx = $('fx'); fx.width = PW * K; fx.height = PH * K
  if (cur >= 4) drawFx(tNow()); else drawIcon(RT)
}
const sm = (a, b, x) => { x = Math.max(0, Math.min(1, (x - a) / (b - a))); return x * x * (3 - 2 * x) }
const mix = (a, b, k) => a.map((v, i) => Math.round(v + (b[i] - v) * k))
const lerp = (a, b, k) => a + (b - a) * k
/* home.html's idle "Run down": each square lights in turn from the top to the point, then the arrow rests */
let AK0 = 0, RT = 0, SPD = 1 // RT: run clock in ms, advanced by the frame loop times the speed slider
const RS1 = { L: 1, S: 1 }, eob = x => { const c = 1.2; return 1 + (c + 1) * (x - 1) ** 3 + c * (x - 1) ** 2 } // ease-out back
/* home.html's run-down timing (rows .2s apart, 2.22s cycle); lit = 1 at the head, a 2-3 square trail behind it, scale pops 1.15x */
function runOn(r, t) {
  if (reduced) return RS1
  const k = (t - AK0) / 1000; if (k <= 0) return RS1
  const u = ((((k * .45 - r * .09 + .3) % 1) + 1) % 1) - .15
  const L = u < -.06 ? 0 : Math.max(0, u < 0 ? 1 + u / .06 : 1 - u / .25), w = sm(0, .9, k)
  return { L: 1 + (L - 1) * w, S: 1 + .15 * (u < 0 ? eob(L) : L) * w }
}
function drawIcon(now) {
  const c = $('ar'), x = c.getContext('2d'), k = 3
  if (c.height !== 100 * k) { c.width = 100 * k; c.height = 100 * k }
  x.setTransform(k, 0, 0, k, 0, 0); x.clearRect(0, 0, 100, 100)
  ARW.forEach(([cc, r]) => {
    const { L, S } = runOn(r, now), s = SA * S; glow(x, 0, k, L)
    x.fillStyle = `rgb(${mix(MONO.f, MONO.on, L)})`; x.beginPath(); x.roundRect(50 + (cc - 2) * PA - s / 2, 50 + (r - 2.5) * PA - s / 2, s, s, s * .2); x.fill()
  })
}
/* ---- canvas for the Done step and Home: arrow squares + Home's dot field ---- */
const FIELD = { // [sf, glow] while a field starts; same maths as home.html's Bloom, Converge and Scan
  bloom: (d, t) => { const rr = t * 230; return [1 - sm(rr - 30, rr, d), Math.exp(-((d - rr) ** 2) / 300) * (1 - sm(1.2, 1.8, t))] },
  converge: (d, t) => [sm(0, .35, t * .9 - (1 - Math.min(1, d / 170)) * .75), 0],
  scan: (d, t, py) => { const y0 = t / 1.3 * (PH + 60) - 30; return [sm(py - 26, py, y0), Math.exp(-((py - y0) ** 2) / 180) * (1 - sm(1.2, 1.6, t))] },
  run: (d, t) => [sm(0, .9, t), 0],
}
const FT = { bloom: 1.8, converge: 2.0, scan: 1.7, run: 1.7 }
const DONE = {
  s: { tH: .8, h: 1100, note: 'Settle: the disc quietly closes in around the arrow and fades while the arrow turns teal and the dots drift in from the edge.',
    c(t) { const k = sm(.3, 1.3, t); return { kc: sm(.5, 1.2, t), disc: 1 - k, ds: 1 - .4 * k, fk: 'converge', fs: .8, idle: 3.2 } } },
  x: { tH: .7, h: 900, note: 'Exhale: the disc draws a small breath in, then swells and fades as the arrow turns teal and one ring of dots blooms out from it.',
    c(t) { return { kc: sm(.5, 1.2, t), disc: 1 - sm(.35, 1.2, t), ds: 1 - .05 * sm(0, .3, t) + .5 * sm(.3, 1.2, t), fk: 'bloom', fs: .4, idle: 3 } } },
  d: { tH: .9, h: 1000, note: 'Dissolve: the arrow squares shrink to dots and join the field, then grow back one row at a time as the teal arrow.',
    c(t) { return { kc: sm(.2, .7, t), disc: 1 - sm(.2, .9, t), sz: r => { const g = sm(1 + r * .12, 1.4 + r * .12, t); return (1 - .75 * sm(0, .7, t)) * (1 - g) + g }, fk: 'bloom', fs: .5, idle: 3.2 } } },
}
// round 1's "Into Home", kept as the Previous option with its four variants
const PV = {
  bloom: { h: 900, note: 'Bloom: the arrow turns teal where it stands while one ring of dots opens outward from it. Home rises in after.', kc: t => sm(.15, .75, t) },
  converge: { h: 1300, note: 'Converge: dots drift in from the edge of the halo toward the arrow, which turns teal as they meet it.', kc: t => sm(1, 1.6, t) },
  scan: { h: 700, note: 'Scan: a soft line of light passes down once. The arrow turns teal as it crosses and the dots stay behind it.', kc: t => sm(0, 1.5, t), kq: (r, py, t) => sm(py - 26, py, t / 1.3 * (PH + 60) - 30) },
  run: { h: 800, note: 'Run down: the arrow turns teal from its top row to its point while the dot field fades in softly.', kc: t => sm(0, 1, t), kq: (r, py, t) => sm(.3 + r * .12, .6 + r * .12, t) },
}
for (const [k, v] of Object.entries(PV)) DONE['p_' + k] = { tH: .05, h: v.h, note: v.note,
  c(t) { return { kc: v.kc(t), kq: v.kq ? (r, py) => v.kq(r, py, t) : null, disc: 1 - sm(0, .5, t), fk: k, fs: 0, idle: 3 } } }
const dn = () => DONE[st.done === 'p' ? 'p_' + st.pv : st.done]
let t4 = 0
const tNow = () => reduced ? 99 : window.__t ?? (performance.now() - t4) / 1000 // __t: debug hook to freeze the timeline
function drawFx(t) {
  const x = $('fx').getContext('2d'), c = dn().c(t), cx = CXH, cxA = reduced ? CXH : CXO + (CXH - CXO) * sm(0, .7, t), R = 170, ti = c.idle == null ? 1e9 : t - c.idle, blend = sm(0, .9, ti), tt = t - c.fs, now = RT
  x.setTransform(K, 0, 0, K, 0, 0); x.clearRect(0, 0, PW, PH)
  const disc = $('disc'), dOn = st.disc === 'on' ? 1 : 0
  disc.style.opacity = c.disc * dOn; disc.style.transform = `translateX(${(cxA - CXO) / IS}px)` + (c.ds ? ` scale(${c.ds})` : '')
  $('dsh').style.opacity = c.disc; $('dsh').style.translate = `${cxA - CXO}px 0`
  if (tt >= 0) for (let j = -11; j <= 16; j++) for (let cc = 0; cc < 21; cc++) {
    const px = cx - 160 + cc * P, py = CY - 40 + j * P, d = Math.hypot(px - cx, py - CY)
    if (j >= 0 && j <= 5 && cc >= 8 && cc <= 12) continue // the arrow squares are drawn below
    let sf = 1, glow = 0
    if (tt < FT[c.fk]) [sf, glow] = FIELD[c.fk](d, tt, py)
    else if (!reduced) { const rr = (Math.max(0, ti) % 6.5) * 36 + 18; glow = ti > 0 ? Math.exp(-((d - rr) ** 2) / 220) * Math.max(0, 1 - rr / 220) * .42 * blend : 0 }
    const mask = (1 - sm(R * .35, R, d)) * sf
    if (mask <= .02) continue
    x.globalAlpha = Math.min(1, mask * (.75 + glow * .9)); x.fillStyle = `rgb(${mix(COLT.f, COLT.on, Math.min(1, glow))})`
    x.beginPath(); x.arc(px, py, 1.5 + glow * .9, 0, 6.283); x.fill()
  }
  ARW.forEach(([cc, r]) => {
    const pp = lerp(PA * IS, P, c.kc), gx = cxA + (cc - 2) * pp, gy = CY + (r - 2.5) * pp
    const kc = c.kq ? c.kq(r, gy) : c.kc, { L, S } = runOn(r, now), on = (1 - kc) * L + kc * (.45 + .55 * L)
    const col = mix(mix(MONO.f, COLT.f, kc), mix(MONO.on, COLT.on, kc), on)
    const s = lerp(SA * IS, P * .74, c.kc) * (c.sz ? c.sz(r) : 1) * ((1 - kc) * S + kc * (.7 + .3 * L)); glow(x, kc, K, L)
    x.globalAlpha = 1; x.fillStyle = `rgb(${col})`; x.beginPath(); x.roundRect(gx - s / 2, gy - s / 2, s, s, s * .2); x.fill()
  })
  x.globalAlpha = 1; x.shadowBlur = 0
}
/* ---- state, screens, options ---- */

/* ---- the app around the artifact's drawing code ---- */
const $ = id => document.getElementById(id)
let PH = 800, P = 16, IS = 1, CXO = 180, CXH = 180, S = 1, COLS = [], t0 = 0, raf = 0, alive = false
// frame per device: icon scale, Home pane (vw, vb, vt); the pane is centred
const DEV = { phone: { is: 1, vw: 0, vb: 182, vt: 44 }, tab: { is: 1.25, vw: 420, vb: 182, vt: 44 }, land: { is: 1, vw: 420, vb: 24, vt: 16 }, desk: { is: 1.4, vw: 420, vb: 60, vt: 40 } }
const cfg = ITS.c // onbg version c, locked
const st = { dev: 'phone', land: 'a', btn: 'e', ind: 'b', flow: 'c', gly: 'd', done: 's', pv: 'bloom', disc: 'on', shd: 'off', tap: 'off', eb: 'off', pad: 'on' }
let cur = 0, beat = 0, flip = 0, gt = 0, granting = false, ph, arr, ico, host, ctx, onDone, granted = {}
const svg = (p, w = 24) => `<svg width="${w}" height="${w}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${p}</svg>`
const ICON = { bell: svg('<path d="M6 17V11a6 6 0 0 1 12 0v6l1.5 2h-15zM10 21h4"/>'), folder: svg('<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2.5h7a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>') }
const small = s => s.replace(/width="24" height="24"/, 'width="16" height="16"')
const CK = i => `<i class="ck" style="--i:${i}">${svg('<path d="M5 12.5l4.5 4.5L19 7.5"/>', 14)}</i>`
const GL = [[ICON.bell, 'Notifications', 'notifications'], [ICON.folder, 'Storage', 'storage']]
const A2 = 'calc(var(--a2)*1px + var(--ex)*1px + ', A3 = 'calc(var(--a3)*1px + var(--ex)*1px + '
const esc = s => String(s ?? '').replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]))

export function mount(el, c, done) {
  ctx = c; host = c.host; onDone = done; alive = true; cur = 0; RT = 0; AK0 = 0
  el.classList.add('s-onb')
  el.innerHTML = `<div class="phone" id="phone" data-step="0" data-ind="b" data-btn="e" data-disc="on" data-shd="off" data-eb="off" data-pad="on">
  <div class="bp" id="bp"></div><div class="cols" id="cols" aria-hidden="true"></div><div class="vig"></div><div class="eb"></div>
  <div class="home" aria-hidden="true">
    <div class="view"><div class="stage" id="stage"></div>
      <div class="b3 hp" style="--d:150"><div class="hint"></div>
        <div class="field"><span>Paste a link</span><span class="go" style="flex:none"><svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="4.5" width="12" height="16" rx="2.5"/><path d="M9.5 4.5V3.8c0-.7.5-1.3 1.2-1.3h2.6c.7 0 1.2.6 1.2 1.3v.7M9.5 11h5M9.5 14.5h5"/></svg></span></div>
        <div class="ex6"><small>Or try one</small><span>YouTube video</span><span>Instagram reel</span><span>X post</span></div></div></div>
    <div class="wm4 hp" id="wm4" style="--d:0"><b>stash</b><small>Paste a link to save it</small></div>
  </div>
  <div class="dshw"><div class="dsh" id="dsh"></div></div>
  <button class="ico" id="ico" aria-label="Get Started" disabled><img class="disc" id="disc" alt="" src="assets/disc.png"><canvas class="arr" id="ar"></canvas></button>
  <canvas id="fx" aria-hidden="true"></canvas>
  <div class="nm" id="nm" aria-hidden="true">stash</div>
  <div class="ind" id="ind" role="progressbar" aria-label="Setup" aria-valuemin="1" aria-valuemax="2"><span class="iv b"><i class="k1"></i><i class="k2"></i></span></div>
  <section class="scr" id="s1"></section><section class="scr" id="s2" aria-label="Permissions"></section><section class="scr" id="s3" aria-label="Where to save"></section>
</div>`
  ph = $('phone'); arr = $('ar'); ico = $('ico')
  ico.onclick = () => { if (!tappable()) return; if (cur === 1) go(2) }
  ph.addEventListener('click', e => {
    if (e.target.closest('[data-grant]')) { grant(); return }
    if (e.target.closest('[data-choose]')) { choose(); return }
    const b = e.target.closest('[data-go]'); if (b) go(+b.dataset.go)
  })
  render(); build(); go(1)
  document.fonts?.ready.then(() => alive && build())
  addEventListener('resize', onResize)
  raf = requestAnimationFrame(frame)
  host.permission('notifications').then(v => { granted.notifications = v === 'granted'; marks() }).catch(() => {})
  host.permission('storage').then(v => { granted.storage = v === 'granted'; marks() }).catch(() => {})
}
export function unmount() { alive = false; cancelAnimationFrame(raf); clearTimeout(beat); clearTimeout(flip); clearTimeout(gt); removeEventListener('resize', onResize) }
let rt; function onResize() { clearTimeout(rt); rt = setTimeout(() => alive && (build(), go(cur, true)), 200) }

function devOf() { const l = ctx.layout; return l === 'land' ? 'land' : l === 'desk' ? 'desk' : l === 'tab' ? 'tab' : 'phone' }
function build() {
  st.dev = devOf()
  const p = ph, v = (k, x) => p.style.setProperty('--' + k, x), d = DEV[st.dev]
  PW = p.parentElement.clientWidth || innerWidth; PH = p.parentElement.clientHeight || innerHeight; IS = d.is
  const vw = d.vw || PW, vl = (PW - vw) / 2
  CXH = vl + vw / 2; CXO = st.dev === 'land' ? CXH : PW / 2
  p.dataset.dev = st.dev; p.dataset.land = st.land; v('W', PW); v('H', PH); v('r', 0); v('is', IS); v('ex', 90 * (IS - 1)); v('ax', CXO); v('vl', vl); v('vw', vw); v('vb', d.vb); v('vt', d.vt)
  const gw = st.dev === 'phone' ? Math.min(360, PW) : 420
  v('gl', (PW - gw) / 2); v('gw', gw)
  S = 1; K = Math.min(2, devicePixelRatio || 1)
  const cols = $('cols'); cols.innerHTML = ''; COLS = []
  const n = Math.max(cfg.n, Math.ceil(PW / (cfg.w + cfg.gap))), per = PH > 1000 ? 11 : PH > 800 ? 9 : 6, total = n * cfg.w + (n - 1) * cfg.gap
  cols.style.left = `${(PW - total) / 2}px`; cols.style.gap = cfg.gap + 'px'
  for (let k = 0; k < n; k++) {
    const col = document.createElement('div'), tr = document.createElement('div'); col.className = 'col'; col.style.width = cfg.w + 'px'; tr.className = 'track'; tr.style.gap = cfg.gap + 'px'
    const items = []; for (let j = 0; j < per; j++) items.push(k * per + j)
    ;[...items, ...items].forEach(i => tr.appendChild(makeCard(i, cfg.w)))
    col.appendChild(tr); cols.appendChild(col)
    COLS.push({ tr, off: k * 90, sp: (k % 2 ? -1 : 1) * (9 + (k * 3.7) % 7) * cfg.sp, half: (tr.offsetHeight + cfg.gap) / 2 })
  }
  layout()
}
function render() {
  const it = (i) => { const [ic, l] = GL[i]; return `${small(ic)}<span>${l}</span>${CK(i)}` }
  const gly = `<div class="gly gd pop" style="--d:450;top:${A2}104px)">${GL.map((g, i) => `<div data-perm="${g[2]}">${it(i)}</div>`).join('')}</div>`
  $('s1').innerHTML = `<div class="pad pop" style="--d:600;top:${A2}30px)"></div><div class="s1b pop" style="--d:700;top:${A2}104px)"><button class="l1" data-go="2">Get Started</button><div class="cap">Press the button</div></div>`
  $('s2').innerHTML = `<div class="pad pop" style="--d:400;top:${A2}40px);height:340px"></div>${gly}
    <div class="acts" style="top:${A2}160px)"><button class="pri pop" data-grant style="--d:600"><span>Grant Permissions</span></button><button class="sec pop" data-go="3" style="--d:750">skip for now</button></div>`
  const web = host.kind !== 'android', folder = web ? (ctx.info?.folder || 'Downloads/Stash') : 'Downloads/Stash'
  const acts3 = `<button class="pri pop" data-go="4" style="--d:450"><span>default folder</span><em>recommended</em></button>${web ? '' : `<button class="sec pop" data-choose style="--d:600">choose folder</button>`}`
  $('s3').innerHTML = `<div class="pad pop" style="--d:300;top:${A3}30px)"></div><div class="mono pop" id="fold" style="--d:300;top:calc(var(--a3)*1px - 120px - var(--ex)*1px)">${web ? 'saves to: ' : 'default: '}${esc(folder)}</div><div class="acts" style="top:${A3}104px)">${acts3}</div>`
}
function marks() { document.querySelectorAll('#s2 [data-perm]').forEach(e => e.classList.toggle('on', !!granted[e.dataset.perm])); $('s2')?.classList.toggle('granted', !!(granted.notifications && granted.storage)) }
function springFrames() { // damped spring: overshoots about 15 percent, settles in one pass
  const f = []; for (let i = 0; i <= 40; i++) { const u = i / 40, p = 1 - Math.exp(-4.5 * u) * Math.cos(u * 2 * Math.PI * 1.25); f.push({ transform: `rotate(${-90 + 90 * p}deg)` }) } return f
}
function tappable() { return cur === 1 }
function go(n, snap) {
  clearTimeout(beat); clearTimeout(flip); clearTimeout(gt); granting = false
  if (reduced && n === 4) { n = 5; snap = true }
  const prev = cur; cur = n
  ph.classList.toggle('snap', !!snap); ph.dataset.step = n
  ;[1, 2, 3].forEach(i => { $('s' + i).classList.toggle('on', i === n); $('s' + i).inert = i !== n })
  marks()
  arr.getAnimations().forEach(a => a.cancel())
  if (n >= 2) { arr.style.transform = 'rotate(0deg)'; if (n === 2 && prev === 1 && !reduced && !snap) arr.animate(springFrames(), { duration: 700, easing: 'linear' }) }
  else arr.style.transform = 'rotate(-90deg)'
  if (n === 1) { AK0 = RT + 350; ph.classList.remove('sa'); beat = setTimeout(() => ph.classList.add('sa'), reduced || snap ? 0 : 350) }
  else if (n === 0) ph.classList.remove('sa')
  else { ph.classList.add('sa'); if (snap || AK0 === 0) AK0 = RT - 3000 }
  if (n < 4) { for (const e of [$('disc'), $('dsh')]) { e.style.opacity = ''; e.style.transform = ''; e.style.translate = '' } }
  else {
    t4 = performance.now() - (n === 5 ? 30000 : 0); ph.style.setProperty('--h', dn().h)
    if (n === 4) flip = setTimeout(() => { cur = 5; ph.dataset.step = 5; finish() }, dn().tH * 1000)
    else finish()
    drawFx(tNow())
  }
  ico.disabled = !tappable()
  ico.setAttribute('aria-label', ['', 'Get Started', 'Grant Permissions', 'Choose where to save'][n] || '')
  ico.tabIndex = tappable() ? 0 : -1; ico.setAttribute('aria-hidden', tappable() ? 'false' : 'true')
  $('ind').setAttribute('aria-valuenow', n === 3 ? 2 : 1)
  drawIcon(RT)
  if (snap) requestAnimationFrame(() => requestAnimationFrame(() => ph.classList.remove('snap')))
}
// Home rises in over the Done canvas; once it has settled the real Home takes its place, pixel for pixel.
function finish() { clearTimeout(flip); flip = setTimeout(() => { if (alive) { ctx.skipBloom = true; onDone() } }, reduced ? 0 : (dn().h + 700)) }
async function grant() {
  if (granting) return; granting = true
  for (const [, , k] of GL) { try { granted[k] = (await host.requestPermission(k)) === 'granted' } catch { granted[k] = false } marks() }
  gt = setTimeout(() => go(3), reduced ? 250 : 1200)
}
async function choose() {
  try { const r = await host.chooseFolder(); if (r && r.label) { $('fold').textContent = r.label; go(4) } } catch (e) { }
}
let last = 0
function frame(now) {
  if (!alive) return
  raf = requestAnimationFrame(frame)
  const dt = Math.min(.05, (now - last) / 1000); last = now
  if (reduced) { if (cur >= 4) drawFx(tNow()); return }
  t0 += dt; RT += dt * 1000 * SPD
  for (const c of COLS) { c.off += c.sp * dt; const h = c.half || 1; c.tr.style.transform = `translateY(${-(((c.off % h) + h) % h)}px)` }
  $('cols').style.transform = cfg.drift ? `translate(${Math.sin(t0 * .35) * 14}px, ${Math.cos(t0 * .27) * 10}px)` : ''
  if (cur >= 4) drawFx(tNow()); else drawIcon(RT)
}
