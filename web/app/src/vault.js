// Vault: the artifact's "Vault final" and docs/DESIGN.md "Vault (final)". Classic folder, solid front from 28%,
// flush sleeve, Album label, Poster gradients with grain 80% and flow 3x as a transform, Line cards for files,
// rules pill (Auto arrows), hold 480 ms for the menu, rule sheet, New folder sheet. The folder and file drawing
// functions are the artifact's own; side 14, gap 12, corners 14 and file tiles 104 high are the owner's later picks.
import { $, $$, IC as UI, esc, size, toast, anim, reduced, header, EASE_IN } from './util.js';
import { emptyHTML, emptyStart } from './draw.js';
import { sentence, chooseType, chooseSite } from './rules.js';

const O = { shape: 'classic', label: 'album', card: 'poster', fin: 'solid', cols: 2 };
const P = { gr: .8, fl: 3, r: 30, ft: .28, st: .19, tw: .7, ow: 0, oo: 0, edge: 0, gs: 1.05, gl: 0, lean: 1, fb: 20, fo: .75, dp: 7, mh: 14, gap: 12 };
const tall = W => Math.round(W * .7); // folders and files are the same size
const KC = { video: '#ff6b5e', audio: '#5fd39a', captions: '#d8d2c4', photo: '#7fa8ff', gif: '#ffc466', playlist: '#b08cff' }, KN = { video: 'Video', audio: 'Audio', captions: 'Captions', photo: 'Photo', gif: 'GIF', playlist: 'Playlist' };
const GL = { video: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M10.5 9.5v5l4-2.5z" fill="currentColor"/>', audio: '<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>', captions: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M7 11h4M13 11h4M7 14.5h7"/>', photo: '<rect x="3.5" y="4.5" width="17" height="15" rx="3"/><circle cx="9" cy="10" r="1.8"/><path d="M4 17.5l5-5 4 4 2.5-2.5 4.5 4.5"/>', gif: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><text x="12" y="14.4" font-size="6.4" text-anchor="middle" fill="currentColor" stroke="none" font-family="Geist" font-weight="600">GIF</text>', playlist: '<path d="M4 7h11M4 12h11M4 17h7"/><path d="M16.5 14.5v5l4.5-2.5z" fill="currentColor"/>', file: '<path d="M7 3.5h7l4 4v13H7z"/><path d="M14 3.5v4h4"/>' };
const gly = (k, s, c) => `<svg width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="${c}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" style="color:${c}" aria-hidden="true">${GL[k] || GL.file}</svg>`;
const GS = {
  poster: ['Poster', [['#5aa0e0', '#eaf4ff', '#b9a8ff', '#2d6fd6', '#9fd8ff'], ['#10304a', '#d8b86a', '#ff5ab4', '#0a1a2a', '#3a8a7a'], ['#ff5a1e', '#ffb02e', '#ff3a8c', '#5a1a8a', '#ff8a3e'], ['#f0b030', '#b8f06a', '#ff5a2e', '#7fe0c0', '#ffd84a'], ['#5a5aff', '#e8d8ff', '#ff7ae0', '#2a2ab0', '#a8c8ff'], ['#c03a2a', '#ffb08a', '#ff5ab4', '#1a1410', '#ff3a2e']]],
  mist: ['Mist', [['#8fa3b8', '#dfe7ee', '#c9c2dc', '#7d93a8', '#b8cdd8'], ['#a89a8c', '#ece2d6', '#d8b8b0', '#8f8274', '#c8c0a8'], ['#9aa89a', '#e2ebdf', '#bcd0c4', '#7f907f', '#d4dcc0'], ['#a598b0', '#ebe4f0', '#c8b4c8', '#8a7d98', '#b8c0d8'], ['#b0a090', '#f0e6da', '#d4c0a0', '#948472', '#c8b8b8'], ['#8aa0a8', '#dde8ea', '#b0c4c8', '#728890', '#c4ccd8']]],
  muted: ['Muted', [['#3e5468', '#9fb4c6', '#8e86ad', '#2c3e52', '#7a9cb0'], ['#2c3a44', '#a8987a', '#a07890', '#1e2a32', '#5a7a72'], ['#6a4a3e', '#b89a72', '#a87080', '#3e2e38', '#9a7a64'], ['#5a5a3e', '#9aa884', '#a8806a', '#6a8a80', '#b0a070'], ['#4a4a6a', '#a8a0c0', '#a08aa8', '#34345a', '#8a98b0'], ['#5a3a38', '#b09080', '#a07888', '#2a2220', '#8a5a50']]],
  deep: ['Deep', [['#14202e', '#3a5a7a', '#3e3a62', '#0c141e', '#2a4a5a'], ['#1a1e1a', '#4a5a3e', '#5a3a4a', '#101210', '#2e4a42'], ['#22161a', '#6a4a32', '#5a2e44', '#140c10', '#4a3a2a'], ['#141a22', '#2e4a5a', '#4a3a5a', '#0a0e14', '#3a5a52'], ['#1c1628', '#4a3e6a', '#5a3a5a', '#100c18', '#36486a'], ['#1e1414', '#5a3a2e', '#5a2e3a', '#120c0c', '#4a2e2a']]],
};
const TINTS = ['#ff5a4e', '#7fa8ff', '#ff7ad9', '#5fd39a', '#ffc466', '#b08cff'];
const hsh = t => [...String(t)].reduce((a, c) => a * 31 + c.charCodeAt(0) >>> 0, 7 * 977 + 1);
const kp = c => `--c0:color-mix(in oklab,${c} 32%,#121212);--c1:color-mix(in oklab,${c} 60%,#fff);--c2:${c};--c3:color-mix(in oklab,${c} 55%,#000);--c4:color-mix(in oklab,${c} 65%,#ffb02e)`;
const tp = t => { const m = (c, p) => `color-mix(in oklab,${t} ${p}%,${c})`; return `--c0:${m('#1a1a1a', 45)};--c1:${m('#fff', 55)};--c2:${m('#888', 60)};--c3:${m('#000', 50)};--c4:${m('#fff', 75)}` };
// a folder colour is [set,index], ['tint',hex] or ['kind',media type]; the engine keeps it as text: poster-3, tint-ff5a4e, kind-video
const toG = c => { if (!c) return null; const [s, v] = String(c).split('-'); if (GS[s]) return [s, (+v || 0) % 6]; if (s === 'tint' && /^[0-9a-f]{6}$/i.test(v)) return ['tint', '#' + v]; if (s === 'kind' && KC[v]) return ['kind', v]; return null };
const fromG = g => g[0] === 'tint' ? 'tint-' + g[1].slice(1) : g[0] + '-' + g[1];
const pv = ([s, v]) => s === 'tint' ? tp(v) : s === 'kind' ? kp(KC[v]) : GS[s][1][v].map((c, j) => `--c${j}:${c}`).join(';');
const pal = f => f.g ? pv(f.g) : GS.poster[1][hsh(f.n) % 6].map((c, j) => `--c${j}:${c}`).join(';');
const sv24 = d => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
const AUTO = sv24('<path d="M20 11a8 8 0 0 0-14.5-4.5M4 13a8 8 0 0 0 14.5 4.5"/><path d="M5 3v4h4M19 21v-4h-4"/>');
const IC = {
  plus: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg>', more: '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><circle cx="5.5" cy="12" r="1.7"/><circle cx="12" cy="12" r="1.7"/><circle cx="18.5" cy="12" r="1.7"/></svg>',
  rules: sv24('<path d="M4 6h9M4 12h6M4 18h9"/><path d="M15 9l3 3-3 3"/>'), search: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4-4"/></svg>',
  sort: sv24('<path d="M4 7h16M4 12h11M4 17h6"/>'), pen: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 20h4L19 9l-4-4L4 16z"/></svg>', dot: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><circle cx="12" cy="12" r="7.5"/><circle cx="12" cy="12" r="3" fill="currentColor"/></svg>',
  op: sv24('<path d="M14 5h5v5M19 5l-8 8M17 14v4a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1h4"/>'), dl: sv24('<path d="M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12"/>'), x: sv24('<path d="M6 6l12 12M18 6L6 18"/>'),
};
const CK2 = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5.5 12.5l4 4 9-9"/></svg>';
const SRC = { youtube: 'youtube.com', yt: 'youtube.com', x: 'x.com', twitter: 'x.com', instagram: 'instagram.com', insta: 'instagram.com', tiktok: 'tiktok.com', reddit: 'reddit.com', soundcloud: 'soundcloud.com', vimeo: 'vimeo.com', twitch: 'twitch.tv', bandcamp: 'bandcamp.com' };
const TYP = { music: 'audio', audio: 'audio', songs: 'audio', podcast: 'audio', podcasts: 'audio', gif: 'gif', gifs: 'gif', video: 'video', videos: 'video', photo: 'photo', photos: 'photo', images: 'photo', pics: 'photo', playlist: 'playlist', playlists: 'playlist', captions: 'captions', subs: 'captions' };
// what the name says, as the engine infers it (docs/RULES.md), for the New folder preview before it is saved
function inferRule(n) { const w = (n || '').toLowerCase().split(/[^a-z0-9]+/).filter(Boolean), s = w.find(x => SRC[x]), t = w.find(x => TYP[x]); return s ? { k: 'site', v: SRC[s] } : t ? { k: 'type', v: TYP[t] } : null }
const ruleOf = f => f.rule ? (f.rule.host ? { k: 'site', v: f.rule.host, t: f.rule.type } : f.rule.type ? { k: 'type', v: f.rule.type } : null) : null;
const ruleTxt = r => r.k === 'site' ? `Links from <em>${esc(r.v)}</em>${r.t ? ` (${esc(r.t)})` : ''} save here.` : `Every <em>${esc(r.v)}</em> download saves here.`;

/* ---- the artifact's folder and file drawing ---- */
function front(W, H, k) { const ft = H * P.ft, R = P.r * k * .6; return `M0 ${ft + R} Q0 ${ft} ${R} ${ft} H${W - R} Q${W} ${ft} ${W} ${ft + R} V${H - R} Q${W} ${H} ${W - R} ${H} H${R} Q0 ${H} 0 ${H - R} Z` }
function sleeve(W, H, k) { const R = P.r * k * .6, t = 12 * k, h = H * P.ft + R + 10; return `M0 ${R} Q0 0 ${R} 0 H${W * .36} Q${W * .41} 0 ${W * .44} ${t * .5} L${W * .47} ${t * .85} Q${W * .49} ${t} ${W * .54} ${t} H${W - R} Q${W} ${t} ${W} ${t + R} V${h} H0 Z` }
function skin(W, H, k) { const F = front(W, H, k); return `<svg class="fr" width="${W}" height="${H}" aria-hidden="true"><path d="${F}" fill="rgba(28,28,28,1)"/><path d="${F}" fill="none" stroke="#fff" stroke-opacity="0" stroke-width="1.2"/></svg>` }
function texts(f, W, H, k) {
  const ft = H * P.ft, px = 12 * k, fs = v => (v * k).toFixed(1) + 'px';
  return `<span class="tx" style="left:${px}px;top:${ft + 8 * k}px;font:600 ${fs(12.5)} Geist;max-width:${W * P.tw}px">${esc(f.n)}</span><span class="tx" style="left:${px}px;top:${ft + 24 * k}px;font:400 ${fs(9)} Geist;color:#9a9a96;max-width:${W - 2 * px}px">${esc(f.t)}</span><span class="tx" style="left:${px}px;bottom:${10 * k}px;font:400 ${fs(9)} Geist;color:#b5b5b0"><b style="font:600 ${fs(20)} Geist;color:#f2f2f0;margin-right:${3 * k}px">${String(f.c).padStart(2, '0')}</b>items</span><span class="tx" style="right:${px}px;bottom:${12 * k}px;font:500 ${fs(9)} 'Geist Mono';color:#b5b5b0">${size(f.z)}</span>`;
}
function badge(f, W, H, k) {
  const r = ruleOf(f); if (!r) return ''; const top = H * P.ft, ic = AUTO.replace('<svg', `<svg width="${(8.5 * k).toFixed(1)}" height="${(8.5 * k).toFixed(1)}"`), txt = r.k === 'site' ? r.v.replace(/\.(com|tv|net|org)$/, '') : r.v;
  return `<span class="rb3" style="right:${9 * k}px;top:${top + 9 * k}px;height:${16 * k}px;padding:0 ${6 * k}px;gap:${3 * k}px;border-radius:${8 * k}px;background:#ffffff10;font:500 ${(8.5 * k).toFixed(1)}px 'Geist Mono';color:#b5b5b0;max-width:${W * .34}px">${ic}<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(txt)}</span></span>`;
}
function folder(f, W) {
  const H = tall(W), k = W / 155;
  return `<div class="fo c-${O.card} s-none f-${O.fin} sh-${O.shape}" style="--t:#888;width:${W}px;height:${H}px;--r:${(P.r * k).toFixed(1)}px;--ow:${P.ow}px;--oo:${P.oo};--gs:${P.gs};--gl:${P.gl};--ln2:${P.lean}deg;--k:${k};--gr:${P.gr};--dur:${(16 / P.fl).toFixed(1)}s;--dl:${hsh(f.n) % 16};${pal(f)};--a:${hsh(f.n) % 360}deg;--ox:${10 + hsh(f.n + 'x') % 28}%;--dp3:0"><i class="cd" style="clip-path:path('${sleeve(W, H, k)}')"></i>
 <div class="ff">${skin(W, H, k)}${texts(f, W, H, k)}${badge(f, W, H, k)}</div></div>`;
}
function fileTile(x, W, H, k) {
  const kd = x.kind, c = KC[kd] || '#9a9a96', R = 14, ic = sz => gly(kd, Math.round(sz * k), c).replace('stroke-width="1.7"', 'stroke-width="1.3"'), fs = v => (v * k).toFixed(1) + 'px', px = 12 * k;
  const [n0, ...unit] = size(x.size).split(' ');
  const pic = x.thumb ? `<span style="position:absolute;inset:0;border-radius:inherit;background:#161616 url(&quot;${esc(x.thumb.replace(/["\\\n]/g, encodeURIComponent))}&quot;) center/cover"></span><span style="position:absolute;inset:0;border-radius:inherit;background:linear-gradient(#000a,#0000 45%,#0000 60%,#000b)"></span>` : '';
  return `<div class="lcc" style="width:${W}px;height:${H}px;border-radius:${R}px;--c:${c}">${pic}<span class="ab" style="left:${px}px;top:${12 * k}px;right:${44 * k}px"><b style="font-size:${fs(12.5)}">${esc(x.n)}</b><span style="font:400 ${fs(9)} Geist;color:#9a9a96;display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(x.at || KN[kd] || 'File')}</span></span><span class="ab" style="right:${px}px;top:${12 * k}px">${ic(22)}</span><span class="ab" style="left:${px}px;bottom:${10 * k}px;font:600 ${fs(20)} Geist;color:#f2f2f0">${n0}<small style="font:400 ${fs(9)} Geist;color:#b5b5b0;margin-left:${3 * k}px">${unit.join(' ')}</small></span><span class="ab" style="right:${px}px;bottom:${12 * k}px"><span class="lx2" style="font-size:${fs(9)}">${esc(x.ext.toUpperCase())}</span></span></div>`;
}

/* ---- state ---- */
let ov, root, ctx, tree = { folders: [] }, panes = [], MENU = null, RS = null, NF = null, SM = 0, SQ = null, opener = null, LP = 0, SA = 0, tid = 0, wasWide = false;
const SOK = { new: 'newest', old: 'oldest', name: 'name', big: 'largest', type: 'type' };
let SO = { k: 'new', ff: 1 }; try { const s = JSON.parse(localStorage.getItem('stash.vault.sort')); if (s && SOK[s.k]) SO = { k: s.k, ff: s.ff === 0 ? 0 : 1 } } catch { }
let SMX = 333, SMY = 60;
const kinds = new Map(); // folder path -> "Video · Audio", from its own listing
/** A folder's own gradient as CSS variables, for the small swatch beside its name. */
export const swatch = (name, colour) => pal({ n: name, g: toG(colour) });
const thumbs = new Map();

export function mount(el, arg, c, came) {
  root = el; ctx = c; MENU = RS = NF = SQ = null; SM = 0;
  el.classList.add('s-v');
  el.innerHTML = `<div class="vov"></div><div class="vfab"><button type="button" data-f="new" aria-label="New folder">${IC.plus}</button><form class="vs" role="search"><input id="sq" placeholder="Search the Vault" aria-label="Search the Vault" autocomplete="off" autocapitalize="off" spellcheck="false" enterkeyhint="search"><button type="button" data-f="search"></button></form></div>`;
  ov = $('.vov', el);
  $('.vfab', el).onclick = e => { const b = e.target.closest('[data-f]'); if (b) b.dataset.f === 'new' ? newFolder() : SQ ? closeSearch() : openSearch() };
  $('.vs', el).onsubmit = e => { e.preventDefault(); $('#sq', el).blur() };
  $('#sq', el).oninput = e => { if (!SQ) return; const had = SQ.q.trim(); SQ.q = e.target.value; panes[panes.length - 1].first = !had; drawLast() };
  slot();
  if (came === 'home' && ctx.cls === 'phone') { // Home's paste bar folds into the button, then the plus comes up
    anim($('.vs', el), [{ width: '100%' }, { width: '61px' }], { duration: 460, easing: EASE_IN });
    anim($('[data-f=new]', el), [{ opacity: 0, transform: 'translateY(20px) scale(.7)' }, { opacity: 1, transform: 'none' }], { duration: 300, delay: 180, easing: EASE_IN, fill: 'backwards' });
  }
  el.addEventListener('keydown', e => {
    if (e.key === 'Escape' && back()) return e.preventDefault();
    if ((e.key === 'Enter' || e.key === ' ') && e.target.matches('.vov [role=button]')) { e.preventDefault(); e.target.click() }
  });
  build(arg || '');
  refresh(true);
  tid = setInterval(() => refresh(false), 5000);
}
/** One pane, or the root beside the open folder on a wide window. */
function build(arg) {
  panes.forEach(p => p.el.remove()); panes = [];
  wasWide = ctx.wide(); root.classList.toggle('split', wasWide);
  if (wasWide) { addPane('', 'p1'); addPane(arg || null, 'p2') } else addPane(arg, 'p1');
}
export function relayout() {
  if (ctx.wide() !== wasWide) { build(panes[panes.length - 1]?.path || ''); refresh(true) }
  drawAll();
}
const newFolder = () => { SA = 1; NF = { n: '', g: rnd1(), mode: 'random', parent: idOf(panes[panes.length - 1].path || ''), type: null, site: null }; drawAll(); setTimeout(() => $('#nfn')?.focus(), 60) };
const openSearch = () => { SQ = { q: '', chip: 'All', items: null }; slot(); $('#sq', root).focus({ preventScroll: true }); runSearch() };
const closeSearch = () => { SQ = null; slot(); drawLast() };
const drawLast = () => { const p = panes[panes.length - 1]; draw(p, !p.first || !SQ?.q.trim()); const q = SQ?.q.trim().toLowerCase(); if (q) fillThumbs(p, (SQ.items || []).filter(x => !x.isF && x.name.toLowerCase().includes(q)).slice(0, 60)) };
/** The round button, or the bar it grows into: the same place and height as Home's paste bar. */
function slot() {
  const f = $('.vs', root), b = $('[data-f=search]', f), i = $('#sq', f);
  $('.vfab', root).classList.toggle('open', !!SQ); $('.vfab [data-f=new]', root).inert = !!SQ;
  b.innerHTML = SQ ? IC.x : IC.search; anim(b.firstElementChild, [{ opacity: 0, transform: 'scale(.5) rotate(-30deg)' }, { opacity: 1, transform: 'none' }], { duration: 260, easing: EASE_IN }); b.setAttribute('aria-label', SQ ? 'Close search' : 'Search');
  i.tabIndex = SQ ? 0 : -1; if (!SQ) { i.value = ''; i.blur() }
}
export function unmount() { clearInterval(tid); ctx.barOpen = !!SQ; for (const u of thumbs.values()) if (u) URL.revokeObjectURL(u); thumbs.clear() }
export function update(arg) {
  const p = panes[panes.length - 1], to = arg || '';
  if (ctx.wide()) { if (p.path !== to) { p.path = to || null; p.open = 1; load(p) } return }
  if (p.path === to) return;
  p.open = to.length > p.path.length ? 1 : -1; p.path = to; load(p);
}
export function back() {
  if (NF || RS || MENU || SM) { NF = RS = MENU = null; SM = 0; drawAll(); return true }
  if (SQ) { closeSearch(); return true }
  return false;
}
export function jobs() { clearTimeout(jobs._t); jobs._t = setTimeout(() => refresh(false), 600) }

function addPane(path, id) { const e = document.createElement('div'); e.className = 'vp pr-flap'; e.id = 'v' + id; root.insertBefore(e, ov); panes.push({ el: e, path, data: null, open: 0, first: true }) }
async function refresh(first) {
  try { tree = await ctx.host.folders() } catch { }
  for (const p of panes) await load(p, !first);
}
async function load(p, quiet) {
  if (p.path == null) { p.data = null; draw(p); return }
  try {
    const d = await ctx.host.vault(p.path);
    const sig = JSON.stringify(d);
    if (quiet && p.sig === sig && !p.open) return;
    p.sig = sig; p.data = d;
  } catch (e) { p.data = { path: p.path, folders: [], files: [], error: e.message } }
  draw(p, quiet && !p.open);
  fillKinds(p);
}
async function fillKinds(p) {
  if (!p.data) return;
  let changed = false;
  await Promise.all(p.data.folders.slice(0, 40).map(async f => {
    try {
      const d = await ctx.host.vault(f.path);
      const ks = [...new Set(d.files.map(x => x.type).filter(Boolean))].slice(0, 2).map(k => KN[k]);
      const t = ks.length ? ks.join(' · ') : d.folders.length ? 'Folders' : 'Empty';
      if (kinds.get(f.path) !== t) { kinds.set(f.path, t); changed = true }
    } catch { }
  }));
  if (changed) draw(p, true);
  fillThumbs(p, p.data.files);
}
async function fillThumbs(p, files) {
  let changed = false;
  for (const x of files) if (!thumbs.has(x.path) && ctx.host.thumb) {
    thumbs.set(x.path, null);
    const u = await ctx.host.thumb({ path: x.path }).catch(() => null); if (u) { thumbs.set(x.path, u); changed = true }
  }
  if (changed) draw(p, true);
}
const idOf = path => { // the tree folder behind a path below the base folder
  let parent = null, f = null;
  for (const name of String(path).split('/').filter(Boolean)) { f = tree.folders.find(x => (x.parent ?? null) === parent && x.name.toLowerCase() === name.toLowerCase()); if (!f) return null; parent = f.id }
  return f ? f.id : null;
};
function node(f) { return { n: f.name, c: f.items, z: f.size, path: f.path, id: f.id ?? idOf(f.path), rule: f.rule || null, g: toG(f.colour), t: kinds.get(f.path) || (f.rule?.type ? KN[f.rule.type] : f.rule?.host || 'Folder'), d: 0 } }
const found = x => ({ ...(x.isF ? node(x) : fnode(x)), [x.isF ? 't' : 'at']: x.chain.length ? 'in ' + x.chain.join(' / ') : 'in the Vault' });
function fnode(x) { return { n: x.name, ext: x.ext || '', kind: x.type || 'file', size: x.size, path: x.path, d: x.modified, thumb: thumbs.get(x.path) || null } }
function sorted(fs, xs) {
  const nm = a => a.n.toLowerCase(), L = [...fs.map(f => ({ ...f, isF: 1, by: f.z })), ...xs.map(x => ({ ...x, isF: 0, by: x.size }))];
  const c = { new: (a, b) => (b.d - a.d) || nm(a).localeCompare(nm(b)), old: (a, b) => (a.d - b.d) || nm(a).localeCompare(nm(b)), name: (a, b) => nm(a).localeCompare(nm(b), undefined, { numeric: true }), big: (a, b) => b.by - a.by, type: (a, b) => String(a.kind || '').localeCompare(String(b.kind || '')) || nm(a).localeCompare(nm(b)) }[SO.k];
  return L.sort((a, b) => SO.ff && a.isF !== b.isF ? b.isF - a.isF : c(a, b));
}

/* ---- drawing ---- */
function drawAll() { panes.forEach(p => draw(p, true)); drawOv() }
function drawOv() {
  const was = !!ov.firstChild, a = document.activeElement, inside = ov.contains(a) ? selOf(a) : null;
  if (!was) opener = selOf(a);
  ov.innerHTML = overlays(); const open = !!ov.firstChild;
  ov.classList.toggle('on', open);
 $('.vfab', root).hidden = open; panes.forEach(p => p.el.inert = open);
  wireMenu(ov); wireRS(ov); wireNF(ov); SA = 0;
  // Focus goes into what opened, stays on the same control through a redraw, and returns on closing.
  const to = open ? (inside && $(inside, ov)) || ((!was || inside) && $('.mn button,.shw button,.shw [role=button]', ov)) : was && opener && $(opener, root);
  if (to) to.focus({ preventScroll: true });
}
/** A selector that finds the same control again after a redraw. */
function selOf(e) {
  if (!e || !root.contains(e)) return null;
  if (e.id) return '#' + CSS.escape(e.id);
  const at = ['data-p', 'data-h', 'data-f', 'data-mi', 'data-s', 'data-m', 'data-g', 'data-a', 'data-k', 'data-v'].find(n => e.hasAttribute(n));
  return at ? `[${at}="${CSS.escape(e.getAttribute(at))}"]` : null;
}
const NONE = { Video: 'No video here.', Audio: 'No audio here.', Photo: 'No photos here.', GIF: 'No GIFs here.', Playlists: 'No playlists here.', Folders: 'No folders here.' };
const btn = (a, label, icon) => ({ a, label, icon });
function draw(p, quiet) {
  const el = p.el, W0 = el.clientWidth || 360, side = ctx.cls === 'medium' ? 24 : P.mh;
  const cols = Math.max(2, Math.floor((W0 - 2 * side + P.gap) / (160 + P.gap)));
  const W = Math.floor((W0 - 2 * side - P.gap * (cols - 1)) / cols), k = W / 155;
  const gs = `grid-template-columns:repeat(${cols},minmax(0,1fr));gap:${P.gap}px`, ins = `--side:${side}px`;
  const v0 = $('.vw', el), y = v0 && !p.open ? v0.scrollTop : 0;
  const had = el.contains(document.activeElement) ? document.activeElement : null, hadKey = had && (had.dataset.p != null ? `[data-p="${CSS.escape(had.dataset.p)}"]` : had.dataset.h ? `[data-h="${had.dataset.h}"]` : had.dataset.chip ? `[data-chip="${had.dataset.chip}"]` : '');
  const q = p === panes[panes.length - 1] && SQ?.q.trim().toLowerCase(); // a search shows matches from the whole Vault in this pane
  if (p.path == null && !q) { el.innerHTML = `<div class="vw pick" style="${ins}"><p class="none">Pick a folder to see it here.</p></div>`; return }
  const hits = q && (SQ.items || []).filter(x => x.name.toLowerCase().includes(q)), d = q ? { folders: hits.filter(x => x.isF), files: hits.filter(x => !x.isF) } : p.data; if (!d) { el.innerHTML = ''; return }
  const isRoot = q || !p.path, fs = d.folders.map(q ? found : node), xs = d.files.map(q ? found : fnode), bare = !q && !fs.length && !xs.length, emp = bare && isRoot;
  if (isRoot && wasWide) root.classList.toggle('split', !emp);
  const CH = q ? ['All', 'Folders', 'Video', 'Audio', 'Photo', 'GIF'] : isRoot ? ['All', 'Video', 'Audio', 'GIF', 'Playlists'] : ['All', 'Folders', 'Video', 'Audio'], at = q ? SQ : p, ch = CH.includes(at.chip) ? at.chip : 'All';
  const want = { Video: 'video', Audio: 'audio', Photo: 'photo', GIF: 'gif', Playlists: 'playlist' }[ch];
  const list = sorted(fs.filter(f => ch === 'All' || ch === 'Folders' || (want && !q && (f.rule?.type === want || String(f.t).toLowerCase().includes(want)))), ch === 'Folders' ? [] : xs.filter(x => ch === 'All' || x.kind === want)).slice(0, q ? 60 : undefined); // shortcut: the first 60 matches, page them if people search huge Vaults
  const chips = `<div class="chips" role="tablist">${CH.map(n => `<span class="${n === ch ? 'on' : ''}" data-chip="${n}" role="tab" tabindex="0" aria-selected="${n === ch}">${n}</span>`).join('')}</div>`;
  const nItems = fs.reduce((s, f) => s + f.c, 0) + xs.length, bytes = fs.reduce((s, f) => s + f.z, 0) + xs.reduce((s, x) => s + x.size, 0);
  const count = q ? `${hits.length} match${hits.length === 1 ? '' : 'es'}` : `${size(bytes)}, ${nItems} item${nItems === 1 ? '' : 's'}`;
  const cells = list.map((n, i) => `<div class="cell${MENU && MENU.n.path === n.path ? ' held' : ''}" data-p="${esc(n.path)}" data-f="${n.isF}" style="--i:${Math.min(i, 6)}" role="button" tabindex="0" aria-label="${esc(n.n)}${n.isF ? ', folder, ' + n.c + ' items' : ''}">${n.isF ? folder(n, W) : fileTile(n, W, tall(W), k)}</div>`).join('');
  const so = `<small class="so">Sorted by ${SOK[SO.k]}</small>`;
  const grid = list.length ? `<div class="grid" style="${gs}">${cells}</div>` : `<p class="none">${q ? !SQ.items ? 'Looking through the Vault…' : hits.length ? NONE[ch] : `Nothing called “${esc(SQ.q.trim())}”.` : NONE[ch]}</p>`;
  let body;
  if (isRoot) {
    body = `${header({ title: 'Vault', count: emp ? '' : count, buttons: [btn('rules', 'Rules', IC.rules), ...(emp ? [] : [btn('sort', 'Sort', IC.sort)])] })}
    ${emp ? `<div class="em">${emptyHTML('vault')}</div>` : `<div class="hs">${so}</div>${chips}${grid}`}`;
  } else {
    const name = p.path.split('/').pop();
    const me = tree.folders.find(x => x.id === idOf(p.path)), r = me && me.rule ? ruleOf(me) : null;
    body = `${header({ title: name, count, back: true, buttons: [btn('more', 'Edit folder', IC.more), btn('sort', 'Sort', IC.sort)] })}
    <div class="hs"><small>${r ? 'auto · ' + (r.k === 'site' ? esc(r.v) : 'every ' + esc(r.v)) : 'moved by hand'}</small>${so}</div>
    ${bare ? `<div class="em">${emptyHTML('folder')}</div>` : chips + grid}`;
  }
  const animIn = !quiet && !reduced() && p.first;
  el.classList.toggle('ap-rise', animIn);
  el.innerHTML = `<div class="vw" style="${ins}">${body}</div>`;
  if (bare) emptyStart(el, emp ? 'vault' : 'folder');
  const v = $('.vw', el); v.scrollTop = y;
  if (p.open && !reduced()) anim(v, p.open > 0 ? [{ opacity: 0, transform: 'translateX(28px)' }, { opacity: 1, transform: 'none' }] : [{ opacity: 0, transform: 'translateX(-28px)' }, { opacity: 1, transform: 'none' }], { duration: p.open > 0 ? 340 : 260, easing: p.open > 0 ? EASE_IN : 'cubic-bezier(.4,0,1,1)' });
  p.first = false; p.open = 0;
  wire(p);
  if (hadKey) $(hadKey, el)?.focus({ preventScroll: true });
}

/* ---- overlays: hold menu, rule sheet, new/edit folder sheet, sort menu ---- */
function overlays() { return `${MENU ? menu() : ''}${SM ? smenu() : ''}${RS ? rsheet() : ''}${NF ? nfsheet() : ''}` }
function menu() {
  const held = MENU.html ? `<div class="cell held" aria-hidden="true" style="position:absolute;left:${MENU.cx}px;top:${MENU.cy}px;width:${MENU.cw}px;pointer-events:none;z-index:9">${MENU.html}</div>` : '';
  return menu0().replace('<div class="mn"', held + '<div class="mn"');
}
function menu0() {
  const n = MENU.n, d = n.isF, r = d ? ruleOf(n) : null, b = (k, ic, t, s) => `<button data-mi="${k}"${k == 'del' ? ' class="dl"' : ''} role="menuitem">${ic}<span>${t}${s ? `<small>${s}</small>` : ''}</span></button>`;
  const L = d ? [b('rule', AUTO, r ? 'Edit rule' : 'Add rule', r ? (r.k == 'site' ? esc(r.v) : 'every ' + esc(r.v)) : 'Let it fill itself'), b('name', IC.pen, 'Rename'), b('col', IC.dot, 'Colour')] : [b('open', IC.op, 'Open')];
  const del = d && n.id != null ? `<i class="mdv"></i>${b('del', IC.dl, 'Remove folder', 'Its files stay, moved up one level')}` : '';
  return `<div class="mnw${SA ? ' an' : ''}" data-w="menu"><div class="mn" role="menu" style="left:${MENU.x}px;top:${MENU.y}px">${L.join('')}${del}</div></div>`;
}
function smenu() {
  const o = [['new', 'Newest'], ['old', 'Oldest'], ['name', 'Name A–Z'], ['big', 'Largest'], ['type', 'Type']];
  return `<div class="mnw${SA ? ' an' : ''}" data-w="sort"><div class="mn" role="menu" style="left:${SMX - 200}px;top:${SMY}px">${o.map(([k, l]) => `<button data-s="${k}" role="menuitemradio" aria-checked="${SO.k == k}"><span class="f1">${l}</span>${SO.k == k ? CK2 : ''}</button>`).join('')}<i class="mdv"></i><button data-s="ff" role="menuitemcheckbox" aria-checked="${!!SO.ff}"><span class="f1">Folders first</span><i class="sw2${SO.ff ? ' on' : ''}"></i></button></div></div>`;
}
const RSI = ['youtube.com', 'x.com', 'instagram.com', 'reddit.com', 'tiktok.com', 'soundcloud.com'], RTY = ['video', 'audio', 'photo', 'gif', 'playlist', 'captions'];
const rsp = pr => `<div class="rr${pr ? '' : ' off'}"><span class="bi">${AUTO}</span><div>${pr ? ruleTxt(pr) : 'No rule. Only what you move here.'}</div></div>`;
function rsheet() {
  const f = RS.f, pr = RS.k != 'none' && RS.v ? { k: RS.k, v: RS.v } : null;
  return `<div class="shw rs${SA ? ' an' : ''}" role="dialog" aria-label="Rule"><div class="sht"><div class="gb"></div><div class="tt"><button data-a="x">Cancel</button><b>Rule</b><button class="go" data-a="ok">Save</button></div>
 <p class="sub">Downloads that match go straight into <em>${esc(f.n)}</em>.</p>
 <div class="cm">${[['site', 'From a site'], ['type', 'By type'], ['none', 'No rule']].map(([k, l]) => `<button data-k="${k}" class="${RS.k == k ? 'on' : ''}">${l}</button>`).join('')}</div>
 ${RS.k == 'site' ? `<input class="nm" id="rsv" placeholder="example.com" value="${esc(RS.v)}" aria-label="Site"><div class="chs">${RSI.map(x => `<button data-v="${x}" class="${RS.v == x ? 'on' : ''}">${x}</button>`).join('')}</div>` : RS.k == 'type' ? `<div class="chs">${RTY.map(x => `<button data-v="${x}" class="${RS.v == x ? 'on' : ''}">${x}</button>`).join('')}</div>` : ''}
 <div id="rsp">${rsp(pr)}</div>${RS.err ? `<p class="fn" style="color:#ff8a80">${esc(RS.err)}</p>` : ''}</div></div>`;
}
const rnd1 = () => { const k = ['poster', 'mist', 'muted', 'deep']; return [k[Math.floor(Math.random() * 4)], Math.floor(Math.random() * 6)] };
// What the two blanks show: what was picked, else the folder's own rule, else (for a new folder) what its name says.
function nfPicked() {
  if (NF.type != null || NF.site != null) return { type: NF.type || '', site: NF.site || '' };
  if (NF.edit) return NF.f.rule ? { type: NF.f.rule.type || '', site: NF.f.rule.host || '' } : null;
  const r = inferRule(NF.n); return r ? { type: r.k === 'type' ? r.v : '', site: r.k === 'site' ? r.v : '' } : null;
}
function nfRule() {
  const r = nfPicked(), own = NF.type != null || NF.site != null;
  return `${sentence(r ? r.type : null, r ? r.site : null, `<b>${esc(NF.n.trim() || 'this folder')}</b>`)}<p class="fn">${!r || (!r.type && !r.site) ? 'No rule. It holds only what you move into it.' : own || NF.edit ? 'Tap a word to change it.' : 'Set by the name. Tap a word to change it.'}</p>`;
}
function pvF() { const ir = inferRule(NF.n); return folder({ n: NF.n || 'New folder', c: NF.c || 0, z: NF.z || 0, t: NF.t || 'Empty', g: NF.g, rule: NF.edit ? NF.f.rule : ir ? { host: ir.k === 'site' ? ir.v : null, type: ir.k === 'type' ? ir.v : null } : null }, 128) }
function nfsheet() {
  const f = NF, ed = f.edit, ks = [...new Set((panes[panes.length - 1].data?.files || []).map(x => x.type).filter(Boolean))].slice(0, 4);
  const sw = g => `<span class="sw${JSON.stringify(g) == JSON.stringify(f.g) ? ' on' : ''}" data-g='${JSON.stringify(g)}' style="${pv(g)}" role="button" tabindex="0" aria-label="${g.join(' ')}"></span>`;
  const body = f.mode == 'random' ? `<div class="cr">${sw(f.g)}<p>A random colour from the sets. New folders get one by default.</p><button data-a="shuf">Shuffle</button></div>`
    : f.mode == 'file' ? (ks.length ? `<div class="ths">${ks.map(kd => `<div data-g='["kind","${kd}"]' class="${f.g[0] == 'kind' && f.g[1] == kd ? 'on' : ''}" style="background:${KC[kd]}22;display:grid;place-items:center">${gly(kd, 26, KC[kd])}</div>`).join('')}</div><p class="fn">The colours come from the kind of file you pick.</p>` : `<p class="fn">A new folder is empty, so it takes its colours from the first file saved in it.</p>`)
      : [['poster', 'Poster'], ['mist', 'Mist'], ['muted', 'Muted'], ['deep', 'Deep'], ['tint', 'Tinted']].map(([k, l]) => `<div class="swr"><span class="l">${l.toUpperCase()}</span>${(k == 'tint' ? TINTS : [0, 1, 2, 3, 4, 5]).map(v => sw([k, v])).join('')}</div>`).join('');
  return `<div class="shw${SA ? ' an' : ''}" role="dialog" aria-label="${ed ? 'Edit folder' : 'New folder'}"><div class="sht"><div class="gb"></div><div class="tt"><button data-a="x">Cancel</button><b>${ed ? 'Edit folder' : 'New folder'}</b><button class="go" data-a="ok">${ed ? 'Save' : 'Create'}</button></div>
 <div class="pvw" id="nfp">${pvF()}</div>
 <span class="fl">NAME</span><input class="nm" id="nfn" value="${esc(f.n)}" placeholder="e.g. Reddit, Music, Trip 2026" maxlength="40" aria-label="Name">
 <span class="fl">RULE</span><div id="nfr">${nfRule()}</div>
 <span class="fl">COLOUR</span><div class="cm">${[['random', 'Random'], ['file', 'From a file'], ['pick', 'Pick']].map(([k, l]) => `<button data-m="${k}" class="${f.mode == k ? 'on' : ''}">${l}</button>`).join('')}</div>${body}${f.err ? `<p class="fn" style="color:#ff8a80">${esc(f.err)}</p>` : ''}</div></div>`;
}
/* ---- wiring ---- */
function wire(p) {
  const el = p.el, on = (e, fn) => { if (!e) return; e.onclick = fn; e.onkeydown = ev => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); fn(ev) } } };
  $$('.grid .cell', el).forEach(c => {
    const path = c.dataset.p, isF = c.dataset.f === '1'; let t;
    const n = () => { const d = SQ?.q.trim() && SQ.items ? { folders: SQ.items, files: SQ.items } : p.data; return isF ? node(d.folders.find(f => f.path === path)) : fnode(d.files.find(x => x.path === path)) };
    c.onpointerdown = () => { LP = 0; t = setTimeout(() => { LP = 1; openMenu(p, { ...n(), isF }, c) }, 480) };
    c.onpointerup = c.onpointerleave = c.onpointercancel = () => clearTimeout(t);
    c.oncontextmenu = e => { e.preventDefault(); if (!LP) { LP = 1; openMenu(p, { ...n(), isF }, c) } };
    on(c, ev => { if (LP) { LP = 0; return } if (isF) goPath(p, path); else openFile(path) });
  });
  $$('[data-chip]', el).forEach(c => on(c, () => { (SQ?.q.trim() ? SQ : p).chip = c.dataset.chip; draw(p, true) }));
  const head = (a, fn) => { const b = $(`[data-h=${a}]`, el); if (b) b.onclick = () => fn(b) };
  head('rules', () => ctx.go('rules'));
  head('sort', b => { const r = b.getBoundingClientRect(), base = root.getBoundingClientRect(); SA = 1; SM = 1; SMX = r.right - base.left; SMY = r.bottom - base.top + 6; drawAll() });
  head('back', () => { const up = p.path.split('/').slice(0, -1).join('/'); if (ctx.wide() && !up) { p.path = null; draw(p); history.replaceState(null, '', '#/vault'); return } if (ctx.wide()) { p.path = up; p.open = -1; history.replaceState(null, '', '#/vault/' + up); load(p); return } ctx.go('vault' + (up ? '/' + up : ''), true) });
  head('more', () => { const f = (panes[0].data?.folders || []).concat(p.data?.folders || []).find(x => x.path === p.path) || { name: p.path.split('/').pop(), path: p.path, items: p.data.files.length, size: 0 }; editFolder({ ...node(f), isF: 1 }) });
}
function goPath(p, path) {
  if (SQ) { SQ = null; slot() }
  if (ctx.wide()) { const q = panes[panes.length - 1]; q.path = path; q.open = 1; history.replaceState(null, '', '#/vault/' + path); load(q); return }
  ctx.go('vault/' + path);
}
async function openFile(path) { try { await ctx.host.open(path) } catch (e) { toast(e.message) } }
function openMenu(p, n, c) {
  const base = root.getBoundingClientRect(), r = c.getBoundingClientRect(), H = n.isF ? 220 : 64, Wp = root.clientWidth, Hp = root.clientHeight;
  const x = Math.max(P.mh, Math.min(r.left - base.left, Wp - P.mh - 200));
  let y = r.bottom - base.top + 8; if (y + H > Hp - 90) y = r.top - base.top - H - 8; y = Math.max(46, Math.min(y, Hp - 90 - H));
  SA = 1; MENU = { n, x, y, html: c.innerHTML, cx: r.left - base.left, cy: r.top - base.top, cw: r.width }; try { navigator.vibrate?.(12) } catch { } drawOv();
}
function wireMenu(el) {
  $$('.mnw', el).forEach(w => {
    if (w.dataset.w == 'sort') { w.onclick = e => { const b = e.target.closest('[data-s]'); if (!b) { SM = 0; return drawAll() } const k = b.dataset.s; if (k == 'ff') SO.ff = SO.ff ? 0 : 1; else { SO.k = k; SM = 0 } localStorage.setItem('stash.vault.sort', JSON.stringify(SO)); drawAll() }; return }
    w.onclick = async e => {
      const b = e.target.closest('[data-mi]'), n = MENU.n; MENU = null; LP = 0; if (!b) return drawAll(); const k = b.dataset.mi; SA = 1;
      if (k == 'rule') { const r = ruleOf(n); RS = { f: n, k: r ? r.k : 'site', v: r ? r.v : '' } }
      else if (k == 'name' || k == 'col') return editFolder(n);
      else if (k == 'open') return openFile(n.path);
      else if (k == 'del') {
        try {
          await ctx.host.removeFolder(n.id, true);
          const undo = ctx.host.restoreFolder && (async () => { try { await ctx.host.restoreFolder() } catch (er) { toast(er.message) } refresh(false) });
          toast(`Removed “${n.n}”. Its files stay where they are.`, undo ? { sub: 'Tap to undo', icon: UI.undo, open: undo, ms: 8000 } : {});
        } catch (er) { toast(er.message) }
        return refresh(false);
      }
      drawAll();
    };
  });
}
function editFolder(n) { SA = 1; NF = { edit: 1, f: n, n: n.n, c: n.c, z: n.z, t: n.t, g: n.g || ['poster', hsh(n.n) % 6], mode: 'pick' }; drawAll() }
// a folder on disk that the tree does not know yet gets a tree entry first, so it can carry a rule and a colour
async function ensureId(n) {
  if (n.id != null) return n.id;
  const parts = n.path.split('/'), up = parts.slice(0, -1).join('/');
  const parent = parts.length > 1 ? await ensureId({ path: up, id: idOf(up) }) : null;
  const r = await ctx.host.createFolder({ name: parts[parts.length - 1], parent, rule: { kind: 'auto' } });
  tree = r.tree || tree; return r.id;
}
function wireRS(el) {
  const w = $('.shw.rs', el); if (!w) return; const inp = $('#rsv', w);
  if (inp) inp.oninput = () => { RS.v = inp.value.trim().toLowerCase(); $('#rsp', w).innerHTML = rsp(RS.v ? { k: 'site', v: RS.v } : null) };
  w.onclick = async e => {
    if (e.target == w) { RS = null; return drawAll() }
    const t = e.target.closest('[data-a],[data-k],[data-v]'); if (!t) return;
    if (t.dataset.k) { const k = t.dataset.k; RS.v = k == 'type' ? 'video' : k == 'site' && RS.k == 'site' ? RS.v : ''; RS.k = k }
    else if (t.dataset.v) RS.v = t.dataset.v;
    else if (t.dataset.a == 'x') RS = null;
    else if (t.dataset.a == 'ok') {
      const rule = RS.k == 'none' || !RS.v ? { kind: 'none' } : RS.k == 'site' ? { kind: 'set', site: RS.v } : { kind: 'set', type: RS.v };
      try { const id = await ensureId(RS.f); tree = await ctx.host.editFolder(id, { rule }); RS = null; return refresh(false) } catch (er) { RS.err = er.message }
    }
    drawAll();
  };
}
function wireNF(el) {
  const w = $('.shw:not(.rs)', el); if (!w) return; const inp = $('#nfn', w);
  inp.oninput = () => { NF.n = inp.value; $('#nfr', w).innerHTML = nfRule(); $('#nfp', w).innerHTML = pvF() };
  w.onclick = async e => {
    const t = e.target.closest('[data-a],[data-m],[data-g]'); if (e.target == w) { NF = null; return drawAll() } if (!t) return;
    if (t.dataset.a === 'type' || t.dataset.a === 'site') {
      const r = nfPicked() || { type: '', site: '' }, what = t.dataset.a;
      return (what === 'type' ? chooseType : chooseSite)(r[what], v => { if (!NF) return; Object.assign(NF, r, { [what]: v }); $('#nfr', w).innerHTML = nfRule(); $(`#nfr [data-a=${what}]`, w).focus() });
    }
    if (t.dataset.m) { NF.mode = t.dataset.m; if (NF.mode == 'random') NF.g = rnd1() }
    else if (t.dataset.g) NF.g = JSON.parse(t.dataset.g);
    else if (t.dataset.a == 'shuf') NF.g = rnd1();
    else if (t.dataset.a == 'x') NF = null;
    else if (t.dataset.a == 'ok') {
      const name = NF.n.trim() || 'New folder', colour = fromG(NF.g), own = NF.type != null || NF.site != null;
      const rule = !own ? null : NF.type || NF.site ? { kind: 'set', ...(NF.site ? { site: NF.site } : {}), ...(NF.type ? { type: NF.type } : {}) } : { kind: 'none' };
      try {
        if (NF.edit) {
          const id = await ensureId(NF.f), o = { colour }; if (name !== NF.f.n) o.name = name; if (rule) o.rule = rule;
          tree = await ctx.host.editFolder(id, o);
          const q = panes[panes.length - 1]; if (o.name && q.path === NF.f.path) { const pa = NF.f.path.split('/'); pa[pa.length - 1] = name; q.path = pa.join('/'); history.replaceState(null, '', '#/vault/' + q.path) }
        } else { const r = await ctx.host.createFolder({ name, parent: NF.parent ?? null, rule: rule || { kind: 'auto' }, colour }); tree = r.tree || tree }
        NF = null; return refresh(false);
      } catch (er) { NF.err = er.message }
    }
    drawAll();
  };
}
async function runSearch() {
  // everything below the base folder, a few levels deep, listed once when the search opens
  const mine = SQ, out = [], walk = async (path, chain, depth) => {
    let d; try { d = await ctx.host.vault(path) } catch { return }
    for (const f of d.folders) { out.push({ ...f, isF: 1, chain }); if (depth < 3 && out.length < 400) await walk(f.path, [...chain, f.name], depth + 1) }
    for (const x of d.files) out.push({ ...x, isF: 0, chain });
  };
  await walk('', [], 0);
  if (SQ === mine) { SQ.items = out; if (SQ.q) drawLast() }
}
