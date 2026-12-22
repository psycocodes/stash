// Queue: the halftone Spotlight and its lanes, then Now, Needs you, Up next and Done today. Every row and lane is
// kept and updated in place, so nothing moves under a finger and a press is never lost.
import { $, $$, IC, esc, reduced, toast, sheet, header, size, fmtT, EASE_IN, EASE_OUT } from './util.js';
import { store } from './store.js';
import { vm, miniFolder, speedText, agoText, today, pictureOf, paintPic } from './model.js';
import { failure, putOff, playlistRow, stageText, captionsNote, shortLink, ERRORS } from './logic.js';
import { emptyHTML, emptyStart } from './draw.js';
import * as job from './job.js';

const DC = { sp: 6.5, r: 1.25, T: 24, g: 1.08, body: .75 }; // the dotted edge
const PAUSE = IC.pause, PLAY = IC.resume, OK = IC.check;
const BOLT = '<svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M13.5 2 4.5 13.5h6.5l-1 8.5 9-11.5h-6.5z"/></svg>';
let root, ctx, sel = null, detail = null, tick = 0, leadId = null, asked = false, anchor = null, seenSize = '';
const nodes = new Map(); // job id -> its lane or row
const finishing = new Set(), lit = new Map(); // id -> when the boost light started
let wasPri = new Set();

export function mount(el, arg, c, from) {
  root = el; ctx = c; nodes.clear(); finishing.clear(); leadId = null; detail = null; anchor = null;
  sel = arg && arg !== 'needs' ? +arg : c.wide() && /^#\/job\//.test(location.hash) ? +location.hash.split('/')[2] : null;
  wasPri = new Set(store.top().filter(j => j.priority).map(j => j.id));
  el.classList.add('s-q', 'bs-tone', 'pvB', 'qlA', 'ic-marble', 'spp-dctail', 'lc-pic');
  el.innerHTML = `<div class="qw bs-tone pvB qlA ic-marble spp-dctail lc-pic"><div class="view">${header({ title: 'Queue', count: ' ', buttons: [{ a: 'clear', label: 'Clear done' }, { a: 'all', label: 'Pause all', icon: PAUSE }] })}<div class="note" hidden></div><div class="body"><div class="lk8w" hidden><div class="spot2 lines la-tone"><div class="pz lead"></div><div class="others"></div></div></div><div class="lists">${[['now', 'Now'], ['needs', 'Needs you'], ['next', 'Up next'], ['done', 'Done today']].map(([g, t]) => `<section data-g="${g}" hidden><h2 class="sec"><span>${t}</span><span></span></h2><div class="list"></div></section>`).join('')}</div></div></div>
  <div class="topf" aria-hidden="true"></div><button class="slimb" type="button" tabindex="-1" aria-label="Back to the downloads"></button><div class="empty">${emptyHTML('queue')}</div></div><div class="dpane"></div>`;
  emptyStart(el, 'queue');
  el.addEventListener('click', click);
  el.addEventListener('keydown', keys);
  for (const s of scrollers()) s.addEventListener('scroll', onScroll, { passive: true });
  render(true, from === 'home');
  if (arg === 'needs') $('section[data-g=needs]', el).scrollIntoView({ block: 'start' });
  tick = setInterval(() => { if (!finishing.size) render() }, 1000);
  seenSize = innerWidth + 'x' + innerHeight;
}
export function unmount() { clearInterval(tick); if (detail != null) { job.unmount(); detail = null } }
export function update(arg) {
  if (arg === 'needs') { $('section[data-g=needs]', root).scrollIntoView({ block: 'start', behavior: reduced() ? 'auto' : 'smooth' }); return }
  sel = arg ? +arg : null; if (ctx.wide()) showDetail(); else if (sel) ctx.go('job/' + sel, true);
}
export function back() { return detail != null && job.back ? job.back() : false }
export function relayout() {
  seenSize = innerWidth + 'x' + innerHeight;
  render(); drawRims();
  // The first visible row stays the first visible row.
  const e = anchor && nodes.get(anchor), s = scroller();
  if (e?.isConnected) s.scrollTop += e.getBoundingClientRect().top - s.getBoundingClientRect().top;
}
export function jobs() {
  const j = leadId != null && store.get(leadId);
  if (j && j.state === 'done' && !j.items?.failed && !finishing.has(j.id)) finish(j);
  if (!finishing.size) render();
  if (detail != null) job.jobs();
}

/* ---- what goes where ---- */
function groups() {
  const g = { spot: [], now: [], needs: [], next: [], done: [] };
  for (const j of store.top()) {
    const o = vm(j);
    if (o.pl) { const p = playlistRow(j); o.line = p.line; o.act = p.act; if (p.group === 'spot') o.st = o.st === 'saving' ? 'saving' : 'run'; if (p.group !== 'done' || today(j.updated)) g[p.group].push(o); continue }
    if (o.st === 'run' || o.st === 'saving') g.spot.push(o);
    else if (o.st === 'paused') g.now.push(o);
    else if (o.st === 'fail' || o.st === 'canceled') g.needs.push(o);
    else if (o.st === 'wait') g.next.push(o);
    else if (today(j.updated)) g.done.push(o);
  }
  g.spot.sort((a, b) => (b.pri - a.pri) || (a.live - b.live) || a.id - b.id);
  g.next.sort((a, b) => (b.pri - a.pri) || a.id - b.id);
  g.done.sort((a, b) => (b.j.updated || 0) - (a.j.updated || 0));
  return g;
}

/* ---- words ---- */
const pct = o => Math.floor(o.p * 100) + '%';
const items = o => o.pl && o.items?.total ? `${o.items.saved}/${o.items.total}` : '';
const meta = o => {
  if (o.live) return '<span class="live">● Recording</span>';
  if (o.pl && !o.items?.total) return `<span>${esc(o.line)}</span>`;
  const step = o.pl ? '' : stageText(o.j), failed = o.pl ? o.items?.failed : 0;
  return `${step ? `<span>${step}</span>` : ''}${o.sp ? `<span>${speedText(o.sp)}</span>` : ''}${failed ? `<span class="bad">${failed} failed so far</span>` : !step && o.bytes ? `<span>${size(o.bytes)}</span>` : ''}<span>${miniFolder(14)} ${esc(o.fold)}</span>`;
};
const big = o => o.live ? `<span class="live">${fmtT(o.secs)}</span>` : items(o) || pct(o);
const spoken = (o, others) => `${o.t}, ${o.pl && o.items?.total ? `${o.items.saved} of ${o.items.total} saved` : `${Math.floor(o.p * 100)} percent`}${others ? `, ${others} more downloading` : ''}`;
const btn = (o, act, label, icon, cls = 'ic') => `<button type="button" class="act ${cls}" data-act="${act}" aria-label="${esc(label)}">${icon}</button>`;
const pauseBtn = o => btn(o, 'pause', `Pause ${o.t}`, PAUSE);
const boostBtn = o => o.pl || o.live || o.pri ? '' : `<button type="button" class="sbo" data-act="now" aria-label="${esc(`Do ${o.t} now`)}">${BOLT}</button>`;

/** Writes only what changed. */
function set(el, html) { if (el && el._h !== html) { el._h = html; const had = el.contains(document.activeElement) ? document.activeElement.dataset.act : null; el.innerHTML = html; if (had) el.querySelector(`[data-act="${had}"]`)?.focus() } }
function make(cls, html) { const d = document.createElement('div'); d.className = cls; d.innerHTML = html; return d }

/* ---- the big card and its lanes ---- */
function drawLead(o, n) {
  const z = $('.pz.lead', root);
  if (leadId !== o.id) {
    const came = leadId != null;
    leadId = o.id; z._h = z._bg = null; z.dataset.id = o.id;
    z.innerHTML = '<span class="bg"></span><span class="gl"></span><button type="button" class="hit"></button><div class="tags"></div><div class="num"></div><div class="dt"></div><div class="btns"></div><svg class="rim" aria-hidden="true"></svg>';
    drawRim(z);
    // Push in: a new lead comes from just above and the lanes make room.
    if (came && !reduced()) {
      z.animate([{ opacity: 0, transform: 'translateY(-12px)' }, { opacity: 1, transform: 'none' }], { duration: 420, easing: EASE_IN });
      $$('.others .ol', root).forEach((e, i) => e.animate([{ transform: 'translateY(-10px)', opacity: .4 }, { transform: 'none', opacity: 1 }], { duration: 380, delay: 60 + i * 50, easing: EASE_IN, fill: 'backwards' }));
    }
  }
  paintPic($('.bg', z), pictureOf(o.j, ctx.host, render), o.bg);
  $('.hit', z).setAttribute('aria-label', spoken(o, n - 1));
  set($('.tags', z), `${o.pri ? `<span class="btag">${BOLT}<em>Boost applied</em></span>` : ''}<span class="chip">${n > 1 && !o.pri ? n + ' DOWNLOADING · ' : ''}${esc((o.pl ? 'PLAYLIST' : o.site || '').toUpperCase())}</span>`);
  set($('.num', z), `<small>${o.live ? 'LIVE' : o.pl ? 'SAVED' : o.st === 'saving' ? 'SAVING' : 'DONE'}</small><div class="n">${o.live ? `<span class="live">${fmtT(o.secs)}</span>` : items(o) || `${Math.floor(o.p * 100)}<span>%</span>`}</div>`);
  set($('.dt', z), `<b>${esc(o.t)}</b><div class="m">${meta(o)}</div>`);
  set($('.btns', z), o.st === 'saving' ? '' : pauseBtn(o));
  updZone(z, o.live ? 1 : o.p);
}
function lane(o) {
  let e = nodes.get(o.id);
  if (!e || !e.classList.contains('ol')) { if (e) fold(e); e = make('ol tone', '<span class="bg"></span><span class="gl"></span><button type="button" class="hit"></button><span class="orb"></span><span class="ot"></span><span class="on"></span><span class="btns"></span>'); e.dataset.id = o.id; nodes.set(o.id, e); e._new = true }
  const pic = pictureOf(o.j, ctx.host, render);
  paintPic($('.bg', e), pic, o.bg); paintPic($('.orb', e), pic, o.bg);
  e.style.setProperty('--p', o.live ? 1 : o.p); e.classList.toggle('lvr', o.live);
  $('.hit', e).setAttribute('aria-label', spoken(o, 0));
  set($('.ot', e), `<b>${esc(o.t)}</b><span class="m7">${meta(o)}</span><span class="hl2"><i></i></span>`);
  set($('.on', e), String(big(o)));
  set($('.btns', e), o.st === 'saving' ? '' : boostBtn(o) + pauseBtn(o));
  return e;
}

/* ---- rows ---- */
function row(o, g) {
  let e = nodes.get(o.id);
  if (!e || !e.classList.contains('row')) { if (e) fold(e); e = make('row', '<div class="hd" role="button" tabindex="0"><span class="th cv"><span class="ok">' + OK + '</span></span><span class="tx"></span><span class="bigp mono"></span><span class="chev" aria-hidden="true">›</span></div><div class="acts"></div>'); e.dataset.id = o.id; nodes.set(o.id, e); e._new = true }
  let m, num = '', acts = '', kind = 'wait';
  const remove = btn(o, 'remove', `Remove ${o.t}`, IC.x);
  if (g === 'needs') {
    const f = failure(o.j, ctx.host.kind === 'web'), act = o.pl ? o.act : f.act;
    kind = 'fail'; m = `<span class="m bad">${esc(o.pl ? o.line : f.short)}</span>`;
    acts = (act === 'retry' ? btn(o, 'retry', `Retry ${o.t}`, IC.retry) : act === 'open' ? btn(o, 'link', `Open link for ${o.t}`, 'Open link', 'pill') : act === 'folder' ? btn(o, 'folder', 'Choose folder', 'Choose folder', 'pill') : '') + remove;
  } else if (g === 'now') { m = `<span class="m">Paused${o.pl ? '' : `<span>·</span><span class="mono">${pct(o)}</span>`}</span>`; num = items(o); acts = btn(o, 'resume', `Resume ${o.t}`, PLAY) }
  else if (g === 'next') { m = `<span class="m">${o.pl ? esc(o.line) : putOff(o.j) || `Waiting${o.bytes ? `<span>·</span><span class="mono">${size(o.bytes)}</span>` : ''}`}</span>`; acts = btn(o, 'now', `Do ${o.t} now`, BOLT + 'Do it now', 'pill bo') }
  else {
    const cc = captionsNote(o.j.missing_subtitles);
    kind = 'done'; m = `<span class="m">${miniFolder(15)} ${esc(o.fold)}${o.bytes ? `<span>·</span><span class="mono">${size(o.bytes)}</span>` : ''}${o.pl ? `<span>·</span>${esc(o.line)}` : `<span>·</span>${agoText(o.j.updated)}`}</span>${cc ? `<span class="m cc">${esc(cc)}</span>` : ''}`;
  }
  e.className = 'row ' + kind + (sel === o.id && ctx.wide() ? ' sel' : '');
  paintPic($('.th', e), pictureOf(o.j, ctx.host, render), o.bg);
  $('.hd', e).setAttribute('aria-label', o.pl && o.items?.total ? `${o.t}, ${o.items.saved} of ${o.items.total} saved` : o.t);
  set($('.tx', e), `<b>${esc(o.t)}</b>${m}`);
  set($('.bigp', e), num);
  set($('.acts', e), acts);
  return e;
}

/** A leaving row or lane folds away. */
function fold(e) {
  e._gone = true;
  if (reduced()) return e.remove();
  const had = e.contains(document.activeElement);
  if (had) focusNear(e);
  e.style.pointerEvents = 'none'; e.setAttribute('inert', '');
  e.animate([{ height: e.offsetHeight + 'px', opacity: 1 }, { height: '0px', opacity: 0, paddingTop: 0, paddingBottom: 0, marginTop: '-8px' }], { duration: 560, easing: EASE_IN, fill: 'forwards' }).finished.then(() => e.remove(), () => e.remove());
}
/** Puts `list` into `box` in order, moving only what is out of place, and folds away the rest. */
function fill(box, list) {
  const keep = new Set(list);
  // A row moving to another section is left for that section to take.
  for (const e of [...box.children]) if (!keep.has(e) && !e._gone && nodes.get(+e.dataset.id) !== e) fold(e);
  let at = box.firstElementChild;
  for (const e of list) {
    while (at?._gone) at = at.nextElementSibling;
    if (e === at) { at = at.nextElementSibling; continue }
    box.insertBefore(e, at);
  }
}

function render(first, arriving) {
  const v = $('.view', root); if (!v) return;
  const held = heldFocus();
  const g = groups(), all = store.top();
  const run = g.spot.length, wait = g.next.length, none = store.ready && !all.length;
  const canPause = all.some(j => ['queued', 'running'].includes(j.state) && !j.live), canResume = !canPause && all.some(j => j.state === 'paused');
  $('.top small', v).textContent = run || wait ? `${run} saving, ${wait} waiting` : g.now.length || g.needs.length ? '' : 'All caught up';
  const pa = $('[data-h=all]', v), name = canResume ? 'Resume all' : 'Pause all';
  if (pa.getAttribute('aria-label') !== name) { pa.setAttribute('aria-label', name); pa.innerHTML = canResume ? PLAY : PAUSE }
  pa.disabled = !canPause && !canResume;
  $('[data-h=clear]', v).hidden = !g.done.length;
  drawNote();

  // Boost: the light runs through the dotted edge once, when "Do it now" takes hold.
  const pri = new Set(all.filter(j => j.priority).map(j => j.id));
  for (const id of pri) if (!wasPri.has(id)) { lit.set(id, performance.now()); requestAnimationFrame(boostFrame) }
  wasPri = pri;

  const [L, ...rest] = g.spot;
  $('.lk8w', v).hidden = !L;
  const seen = new Set();
  if (L) { drawLead(L, run); const was = nodes.get(L.id); if (was) { nodes.delete(L.id); fold(was) } } else leadId = null;
  const lanes = rest.map(lane); rest.forEach(o => seen.add(o.id));
  const lists = ['now', 'needs', 'next', 'done'].map(k => { g[k].forEach(o => seen.add(o.id)); return [k, g[k].map(o => row(o, k))] });
  // Forget what left the queue before the boxes are filled, so those fold away and moves just move.
  for (const [id] of nodes) if (!seen.has(id)) nodes.delete(id);
  fill($('.others', v), lanes);
  for (const [k, list] of lists) {
    const s = $(`section[data-g=${k}]`, v);
    fill($('.list', s), list);
    s.hidden = !list.length; $('.sec span:last-child', s).textContent = list.length;
  }
  // Rows come one after the other; on opening the Queue only when they were just stashed.
  let step = 0;
  for (const e of nodes.values()) if (e._new) { e._new = false; if ((!first || arriving) && !reduced()) e.animate([{ opacity: 0, transform: 'translateX(-28px)' }, { opacity: 1, transform: 'none' }], { duration: 480, delay: 50 * Math.min(step++, 6), easing: EASE_IN, fill: 'backwards' }) }

  if (held) refocus(held);
  root.classList.toggle('none', none);
  root.classList.toggle('split', ctx.wide() && !none);
  $('.empty', root).classList.toggle('on', none);
  mini(L, g.spot);
  askFolder(g.needs);
  if (ctx.wide() && !none) showDetail(g); else if (detail != null) { job.unmount(); detail = null; $('.dpane', root).innerHTML = '' }
}

/** A pressed control keeps the focus when its download moves between the card, a lane and a section. */
function heldFocus() {
  const a = document.activeElement, item = $('.view', root).contains(a) && a.closest('[data-id]');
  return item ? { id: +item.dataset.id, act: a.dataset.act } : null;
}
function refocus({ id, act }) {
  const e = leadId === id ? $('.pz.lead', root) : nodes.get(id), a = document.activeElement;
  if (!e || (e.contains(a) && a.dataset.act === act)) return;
  const other = { pause: 'resume', resume: 'pause' }[act];
  (act && ($(`[data-act="${act}"]`, e) || (other && $(`[data-act="${other}"]`, e))) || $('.hd,.hit', e))?.focus({ preventScroll: true });
}

/* ---- links the last stash skipped ---- */
function drawNote() {
  const n = $('.note', root), s = ctx.note;
  n.hidden = !s?.length;
  if (!s?.length) return;
  const names = s.map(x => shortLink(x.url));
  set(n, `<div>${s.length === 1 ? `1 link skipped: ${esc(names[0])} is not supported.` : `${s.length} links skipped. stash does not support them:<br>${names.slice(0, 3).map(esc).join('<br>')}${s.length > 3 ? `<br><button type="button" class="more" data-h="skipped">and ${s.length - 3} more</button>` : ''}`}</div><button type="button" class="x" data-h="unnote" aria-label="Close">${IC.x}</button>`);
}

/** The folder is gone for every download, so it is asked for once. */
function askFolder(needs) {
  const lost = needs.filter(o => o.j.error_code === 'folder_lost');
  if (!lost.length) { asked = false; return }
  if (asked || ctx.host.kind !== 'android') return;
  asked = true;
  const d = sheet('Can’t open the folder', `<h2>Can’t open the folder</h2><p>${ERRORS.folder_lost[1]}</p><button type="button" class="main">Choose folder</button>`);
  $('.main', d).onclick = () => { d.close(); pickFolder() };
}
async function pickFolder() {
  try {
    const r = await ctx.host.chooseFolder(); if (!r) return;
    ctx.info = { ...ctx.info, folder: r.label };
    for (const j of store.top().filter(j => j.error_code === 'folder_lost')) store.put(await ctx.host.control(j.id, 'retry'));
  } catch (e) { toast(e.message) }
}

/* ---- presses ---- */
function click(e) {
  const h = e.target.closest('[data-h]')?.dataset.h;
  if (h === 'all') return pauseAll();
  if (h === 'clear') return clearDone();
  if (h === 'unnote') { ctx.note = null; return drawNote() }
  if (h === 'skipped') return void sheet('Skipped links', `<h2>Skipped links</h2><p>stash does not support them.</p>${ctx.note.map(x => `<p>${esc(shortLink(x.url))}</p>`).join('')}`);
  if (e.target.closest('.slimb')) return scroller().scrollTo({ top: 0, behavior: reduced() ? 'auto' : 'smooth' });
  const item = e.target.closest('[data-id]'); if (!item) return;
  const id = +item.dataset.id, a = e.target.closest('[data-act]')?.dataset.act;
  if (a) return act(id, a);
  if (e.target.closest('.hd,.hit')) open(id);
}
function keys(e) {
  const at = e.target.closest?.('.hd,.hit'); if (!at) return;
  if ((e.key === 'Enter' || e.key === ' ') && at.classList.contains('hd')) { e.preventDefault(); return open(+at.parentElement.dataset.id) }
  if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
  e.preventDefault();
  const all = stops(), i = all.indexOf(at) + (e.key === 'ArrowDown' ? 1 : -1);
  all[i]?.focus();
}
const stops = () => $$('.pz .hit, .others .hit, section:not([hidden]) .hd', root).filter(e => !e.closest('[inert]'));
function focusNear(gone) {
  const all = stops(), i = all.findIndex(e => gone.contains(e));
  (all[i + 1] || all[i - 1] || $('[data-h=all]', root))?.focus();
}
function open(id) {
  if (ctx.wide()) { sel = id; ctx.opened = id; history.replaceState(null, '', '#/job/' + id); render() }
  else ctx.go('job/' + id);
}
async function act(id, a) {
  if (a === 'link') { const u = store.get(id)?.url; if (/^https?:/i.test(u)) window.open(u, '_blank', 'noopener'); return }
  if (a === 'folder') return pickFolder();
  try { store.put(await ctx.host.control(id, a)) } catch (e) { toast(e.message) }
}
async function pauseAll() {
  const all = store.top(), run = all.filter(j => ['queued', 'running'].includes(j.state) && !j.live);
  const list = run.length ? run : all.filter(j => j.state === 'paused');
  for (const j of list) { try { store.put(await ctx.host.control(j.id, run.length ? 'pause' : 'resume')) } catch (e) { toast(e.message); break } }
}
async function clearDone() {
  for (const j of store.top().filter(j => j.state === 'done' && !j.items?.failed)) { try { store.put(await ctx.host.control(j.id, 'remove')) } catch (e) { toast(e.message); break } }
}

/* ---- scrolling: the header and the big card leave, a slim bar takes their place ---- */
const cols = () => document.getElementById('app').classList.contains('cols');
const scrollers = () => [$('.view', root), $('.lists', root)];
const scroller = () => scrollers()[cols() ? 1 : 0];
function onScroll() {
  if (seenSize === innerWidth + 'x' + innerHeight) {
    const s = scroller(), top = s.getBoundingClientRect().top;
    anchor = s.scrollTop > 0 ? +([...nodes.values()].filter(e => e.isConnected).find(e => e.getBoundingClientRect().bottom > top + 1 && e.classList.contains('row'))?.dataset.id || 0) : 0;
  }
  const g = groups().spot; mini(g[0], g);
}
function mini(L, spot) {
  const v = $('.view', root), b = $('.slimb', root), z = $('.pz.lead', root);
  const on = !!L && !cols() && v.scrollTop > z.offsetHeight * .8 + 40;
  if (L) {
    set(b, `<span class="sst">${spot.slice(0, 3).map(o => '<i></i>').join('')}</span><span class="stx"><b>${esc(L.t)}</b><small>${spot.length} downloading</small></span><span class="spc">${big(L)}</span>`);
    $$('.sst i', b).forEach((e, i) => paintPic(e, pictureOf(spot[i].j, ctx.host, render), spot[i].bg));
  }
  b.classList.toggle('on', on); b.tabIndex = on ? 0 : -1;
  $('.topf', root).classList.toggle('on', !cols() && v.scrollTop > 8);
}

/* ---- the dotted edge ---- */
function rrPath(w, h, r, o) { const x0 = o, y0 = o, x1 = w - o, y1 = h - o; r = Math.min(r, (h - 2 * o) / 2); return `M${x0 + r} ${y0} H${x1 - r} A${r} ${r} 0 0 1 ${x1} ${y0 + r} V${y1 - r} A${r} ${r} 0 0 1 ${x1 - r} ${y1} H${x0 + r} A${r} ${r} 0 0 1 ${x0} ${y1 - r} V${y0 + r} A${r} ${r} 0 0 1 ${x0 + r} ${y0}` }
let watcher = null;
function drawRim(z) {
  watcher ||= new ResizeObserver(es => es.forEach(e => dots(e.target)));
  watcher.disconnect(); watcher.observe(z);
}
function drawRims() { const z = $('.pz.lead', root); if (z?.offsetWidth) dots(z) }
function dots(z) {
  const s = $('svg.rim', z), w = z.offsetWidth, h = z.offsetHeight; if (!s || !w) return;
  s.setAttribute('viewBox', `0 0 ${w} ${h}`); s.innerHTML = `<path d="${rrPath(w, h, 22, 1.2)}" fill="none"/>`;
  const P = s.firstChild, len = P.getTotalLength(), n = Math.floor(len / DC.sp); let o = '';
  for (let i = 0; i < n; i++) { const q = P.getPointAtLength(i / n * len); o += `<circle class="dd" cx="${q.x.toFixed(1)}" cy="${q.y.toFixed(1)}" r="${DC.r}"/>` }
  s.innerHTML = `<g class="sd">${o}</g>`; s._n = n; z._p = null; updZone(z, +z.style.getPropertyValue('--p') || 0);
}
/** Fills the edge to `p`. `glow` is the boost light: how far round it has run and how strong it is. */
function updZone(z, p, glow) {
  z.style.setProperty('--p', p);
  const s = $('svg.rim', z); if (!s?._n || (!glow && (z._lit || z._p === p))) return;
  z._p = glow ? null : p;
  const n = s._n, k = Math.floor(p * n), live = p > 0 && p < 1;
  [...s.firstChild.children].forEach((e, i) => {
    let cls = 'dd', r = DC.r, o = '', fill = '';
    if (i < k) { const b = k - 1 - i; cls = 'dd on'; if (live && b < DC.T) { const f = 1 - b / DC.T; r = DC.r * (1 + f * DC.g); o = (DC.body + (1 - DC.body) * f).toFixed(2); if (!b) cls += ' hd2' } else o = p >= 1 ? '' : String(DC.body) }
    if (glow) { const b = (((glow.at * n - i) % n) + n) % n, f = (b < 46 ? 1 - b / 46 : 0) * glow.k; if (f > .02) { r = Math.max(r, DC.r * (1 + f * 1.5)); o = 1; cls = 'dd'; fill = f > .93 ? '#fff6d6' : `rgb(255 203 61 / ${(.4 + .6 * f).toFixed(2)})` } }
    e.setAttribute('class', cls); e.setAttribute('r', r.toFixed(2)); e.style.opacity = o; e.style.fill = fill;
  });
}
function boostFrame(now) {
  const z = root && $('.pz.lead', root); if (!z?.isConnected) return;
  const t0 = lit.get(+z.dataset.id); if (t0 == null) return;
  const t = (now - t0) / 1000, sm = (a, b, x) => { x = Math.max(0, Math.min(1, (x - a) / (b - a))); return x * x * (3 - 2 * x) };
  z.classList.toggle('bz', t < 2.6);
  if (t >= 2.6 || reduced()) { lit.delete(+z.dataset.id); z._lit = false; z._p = null; return updZone(z, +z.style.getPropertyValue('--p')) }
  z._lit = true; updZone(z, +z.style.getPropertyValue('--p'), { at: t / 1.1, k: sm(0, .15, t) * (1 - sm(2.1, 2.6, t)) });
  requestAnimationFrame(boostFrame);
}

/** The finishing edge: it closes and glows once, the number turns into "Saved", then the card steps down. */
async function finish(j) {
  const z = root?.isConnected && $(`.pz[data-id="${j.id}"]`, root); if (!z) return;
  finishing.add(j.id); z._lit = false; updZone(z, 1);
  set($('.num', z), '<small>DONE</small><div class="n">Saved</div>'); set($('.btns', z), '');
  const o = vm(j); set($('.dt', z), `<b>${esc(o.t)}</b><div class="m"><span>${miniFolder(14)} ${esc(o.fold)}</span></div>`); // no speed or step left over
  const still = reduced();
  if (!still) $('svg.rim', z).animate([{ opacity: 1 }, { opacity: .55 }, { opacity: 1 }], { duration: 700, easing: 'ease-in-out' });
  await new Promise(r => setTimeout(r, 1100));
  if (!still) await z.animate([{ opacity: 1, transform: 'none' }, { opacity: 0, transform: 'translateY(6px)' }], { duration: 300, easing: EASE_OUT, fill: 'forwards' }).finished;
  finishing.delete(j.id); if (!root.isConnected) return;
  z.getAnimations().forEach(a => a.cancel()); leadId = null; render();
  if (!still) z.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 260, easing: 'ease-out' });
}

/* ---- wide windows: the list and its page side by side ---- */
function showDetail(g = groups()) {
  const d = $('.dpane', root);
  const id = sel != null && store.get(sel) ? sel : (g.spot[0] || g.next[0] || g.done[0])?.id ?? null;
  $$('.row', root).forEach(r => r.classList.toggle('sel', +r.dataset.id === id));
  $$('.ol,.pz', root).forEach(r => r.classList.toggle('sel', +r.dataset.id === id));
  if (detail === id && d.firstChild) return;
  if (detail != null) job.unmount();
  detail = id; d.innerHTML = '';
  if (id == null) { d.innerHTML = '<div class="dempty">Pick a download to see it here.</div>'; return }
  const el = document.createElement('div'); el.className = 'dscr'; d.appendChild(el);
  job.mount(el, String(id), { ...ctx, embedded: true, go: p => { if (p === 'queue') { sel = null; job.unmount(); detail = null; d.innerHTML = ''; render() } else ctx.go(p) } });
}
