// Home: the artifact's "Final render" (round 7). Halo + Bloom start + faint Ripple idle, Android teal,
// spacing "Yours" (halo -72, words 10, above 18, dock 106), the three examples under the Paste box.
import { $, $$, IC, esc, sm, mix, reduced, toast, anim, EASE_IN } from './util.js';
import { store } from './store.js';

const C = { on: [150, 242, 228], f: [26, 150, 138], acc: '#9FF0E4' }, P = 16, R = 170;
const V = { halo: -72, words: 10, above: 18, dock: 106 };
const ARW = [[2, 0], [2, 1], [2, 2], [0, 3], [2, 3], [4, 3], [1, 4], [2, 4], [3, 4], [2, 5]];
const EXS = [['YouTube video', 'youtube.com/watch?v=dQw4w9WgXcQ'], ['Instagram reel', 'instagram.com/reel/C1x2y3'], ['X post', 'x.com/stash/status/1820']];
let root, ctx, gk = 0, clip = '', ro;

export function mount(el, arg, c) {
  root = el; ctx = c;
  el.classList.add('s-home');
  el.innerHTML = `<div class="view y-halo" style="--acc:${C.acc}"><div class="stage"><canvas aria-hidden="true"></canvas><div class="wm4"><b>stash</b><small>Paste a link to save it</small></div></div>
 <div class="b3" style="margin-top:${V.above}px"><div class="emw"></div><div class="hint" data-a="clip"></div>
 <form class="field" autocomplete="off"><input type="url" inputmode="url" placeholder="Paste a link" aria-label="Paste a link" spellcheck="false" autocapitalize="off"><button class="go" type="submit" aria-label="Paste or download">${IC.paste}</button></form>
 <div class="ex6"><small>Or try one</small>${EXS.map(([l, u]) => `<span data-u="${u}" role="button" tabindex="0">${l}</span>`).join('')}</div></div></div>`;
  const inp = $('input', el), form = $('form', el);
  inp.oninput = () => embed();
  form.onsubmit = e => { e.preventDefault(); go() };
  $('.go', el).onclick = async e => {
    if (inp.value.trim()) return;           // a link is in: the form submits it
    e.preventDefault();
    let t = clip;
    if (!t) { try { t = await navigator.clipboard?.readText?.() } catch { } }
    if (t && parse(t)) { inp.value = t.trim(); embed() } else inp.focus();
  };
  $('.hint', el).onclick = () => { if (clip) { inp.value = clip; embed() } };
  $$('.ex6 span', el).forEach(s => s.onclick = s.onkeydown = e => { if (e.type == 'keydown' && e.key !== 'Enter') return; inp.value = 'https://' + s.dataset.u; embed() });
  grid(!!ctx.skipBloom); ctx.skipBloom = false;
  let sz = el.offsetWidth + 'x' + el.offsetHeight;
  ro = new ResizeObserver(() => { const n = el.offsetWidth + 'x' + el.offsetHeight; if (n !== sz) { sz = n; regrid() } }); ro.observe(el);
  readClip();
}
export function unmount() { gk++; ro && ro.disconnect() }

async function readClip() {
  let t = '';
  try { t = (await ctx.host.clipboard()) || '' } catch { }
  t = t.trim();
  const u = parse(t);
  clip = u && /^https?:\/\//i.test(t) ? t : '';
  const h = $('.hint', root);
  if (!h) return;
  h.innerHTML = clip ? `${IC.link}<span>Copied just now:</span><b>${esc(u.hostname.replace(/^www\./, ''))}/…</b>` : '';
  regrid();
}
function parse(v) { let u = (v || '').trim(); if (!u || /\s/.test(u)) return null; if (!/^https?:\/\//i.test(u)) u = 'https://' + u; try { const x = new URL(u); return x.hostname.includes('.') ? x : null } catch { return null } }

function embed() {
  const inp = $('input', root), w = $('.emw', root), u = parse(inp.value);
  $('.go', root).innerHTML = inp.value.trim() ? IC.dl : IC.paste;
  if (!inp.value.trim() || !u) { w.innerHTML = ''; regrid(); return }
  const h = u.hostname.replace(/^www\./, '');
  w.innerHTML = `<div class="emb"><span class="th gen">${esc(h.slice(0, 2).toUpperCase())}</span><div class="t"><b>${esc(h)}</b><small>${esc(h)} · link</small></div><em data-a="dl" role="button" tabindex="0">Download</em></div>`;
  $('[data-a="dl"]', w).onclick = go;
  regrid();
}
let busy = false;
async function go() {
  const inp = $('input', root), u = parse(inp.value);
  if (!u) { if (inp.value.trim()) toast('That is not a link stash can open'); inp.focus(); return }
  if (busy) return; busy = true;
  try {
    const { job: j, jobs } = await ctx.host.submit({ url: u.href });
    if (!j) { toast('stash does not support this link.'); return }
    jobs.forEach(store.put);
    inp.value = ''; $('.emw', root).innerHTML = ''; clip = ''; $('.hint', root).innerHTML = '';
    const bd = $('.nav .bd'); if (bd) anim(bd, [{ transform: 'scale(1.35)' }, { transform: 'none' }], { duration: 380, easing: EASE_IN });
    ctx.go('job/' + j.id);
  } catch (e) { toast(e.message) } finally { busy = false }
}

let rg = 0;
function regrid() { clearTimeout(rg); rg = setTimeout(() => grid(true), 60) }

/* The dot grid, as in the artifact: Bloom plays once, then the faint Ripple loops. */
function grid(skip) {
  const ph = root, cv = $('canvas', ph); if (!cv) return;
  const W = cv.clientWidth, Ht = cv.clientHeight; if (!W || !Ht) return;
  const dpr = Math.min(2, devicePixelRatio || 1); cv.width = W * dpr; cv.height = Ht * dpr;
  const x = cv.getContext('2d'); x.scale(dpr, dpr);
  const cols = (Math.floor(W / P) - 1) | 1, rows = Math.floor(Ht / P), ox = (W - (cols - 1) * P) / 2, oy = (Ht - (rows - 1) * P) / 2, ac = Math.floor((cols - 5) / 2);
  const pr = ph.getBoundingClientRect(), c0 = cv.getBoundingClientRect().top - pr.top;
  const ar = Math.max(1, Math.min(rows - 9, Math.round((ph.offsetHeight / 2 - c0 - 75 - oy) / P) + Math.round(V.halo / P)));
  const idx = new Map(ARW.map(([c, r], i) => [(r + ar) * 1000 + c + ac, [r, i, Math.hypot(c - 2, r - 2.5)]])), cx = ox + (ac + 2) * P, cy = oy + (ar + 2.5) * P;
  const wm = $('.wm4', ph); wm.style.left = W / 2 + 'px'; wm.style.top = (oy + (ar + 6.6) * P + V.words) + 'px';
  if (!skip) anim(wm, [{ opacity: 0 }, { opacity: 0, offset: .55 }, { opacity: 1 }], { duration: 2200, easing: 'ease-out' });
  const still = reduced(), t0 = performance.now() - (skip || still ? 3000 : 0), T1 = 1.8, key = ++gk;
  const frame = now => {
    if (!cv.isConnected || gk !== key) return;
    const t = still ? 9 : (now - t0) / 1000, ti = t - T1, blend = sm(0, .9, ti);
    x.clearRect(0, 0, W, Ht);
    for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) {
      const px = ox + c * P, py = oy + r * P, d = Math.hypot(px - cx, py - cy), A = idx.get(r * 1000 + c);
      let mask = 1 - sm(R * .35, R, d), on = 0, glow = 0, sf = 1, son = 1;
      if (ti < 0) { const rr = t * 230; son = A ? sm(A[2] * .16, A[2] * .16 + .45, t) : 0; sf = 1 - sm(rr - 30, rr, d); glow = Math.exp(-((d - rr) ** 2) / 300) * (1 - sm(1.2, 1.8, t)) }
      if (A) on = ti < 0 ? son : 1; else if (ti >= 0 && !still) { const rr = (ti % 6.5) * 36 + 18; glow = Math.exp(-((d - rr) ** 2) / 220) * Math.max(0, 1 - rr / 220) * .42 * blend }
      mask *= sf; if (mask <= .02 && on <= 0) continue;
      if (A && on > 0) { const s = P * (.34 + .4 * on), col = mix(C.f, C.on, on); x.globalAlpha = Math.max(.35 * Math.min(1, on * 4), on) * Math.max(.6, mask || .6); x.fillStyle = `rgb(${col})`; x.beginPath(); x.roundRect(px - s / 2, py - s / 2, s, s, s * .2); x.fill() }
      else { const col = mix(C.f, C.on, Math.min(1, glow)); x.globalAlpha = Math.min(1, mask * (.75 + glow * .9)); x.fillStyle = `rgb(${col})`; x.beginPath(); x.arc(px, py, 1.5 + glow * .9, 0, 6.283); x.fill() }
    }
    x.globalAlpha = 1;
    if (!still) requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
