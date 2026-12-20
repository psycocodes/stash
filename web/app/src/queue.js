// Queue: the artifact's round 12 (all decided). Spotlight with Lines and the lead's Picture, Long tail dotted edge,
// slim bar "All running" on scroll, Edge closes then Steps down to finish, Push in for Do it now, rows with the
// halftone bar grouped Now / Needs you / Up next / Done today. Finished rows stay until cleared.
import { $, $$, IC, sv, esc, anim, reduced, toast, EASE_IN } from './util.js';
import { store } from './store.js';
import { vm, miniFolder, speedText, agoText, today, size, fmtT } from './model.js';
import * as job from './job.js';

const SVGNS = 'http://www.w3.org/2000/svg';
const DC = { sp: 6.5, r: 1.25, T: 24, g: 1.08, body: .75 }; // Long tail: dots + comet, C8.dctail
const PAUSE = sv('<path d="M9 6v12M15 6v12"/>', 2, 14), PLAY = sv('<path d="M8 5.5v13l10.5-6.5z" fill="currentColor"/>', 2, 14);
const OK = sv('<path d="M5 12.5l4.5 4.5L19 7.5"/>', 2.4, 20), BOLT = `<svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M13.5 2 4.5 13.5h6.5l-1 8.5 9-11.5h-6.5z"/></svg>`;
const GRIP = '<svg width="10" height="16" viewBox="0 0 10 16" fill="currentColor" aria-hidden="true"><circle cx="2.5" cy="3" r="1.3"/><circle cx="7.5" cy="3" r="1.3"/><circle cx="2.5" cy="8" r="1.3"/><circle cx="7.5" cy="8" r="1.3"/><circle cx="2.5" cy="13" r="1.3"/><circle cx="7.5" cy="13" r="1.3"/></svg>';
let root, ctx, sel = null, lastSpot = '', prevStates = new Map(), finishing = new Set(), detail = null, tick = 0;

export function mount(el, arg, c) {
  root = el; ctx = c; sel = arg ? +arg : null; lastSpot = ''; finishing.clear(); prevStates = new Map(store.top().map(j => [j.id, j.state]));
  el.classList.add('s-q', 'bs-tone', 'pvB', 'qlA', 'ic-marble', 'spp-dctail', 'lc-pic');
  el.innerHTML = `<div class="qw bs-tone pvB qlA ic-marble spp-dctail lc-pic"><div class="view" id="qview"></div><div class="mini9 slim sl10-stack" role="button" aria-label="Back to the top"></div>
  <div class="empty"><div class="ln"></div><b>Nothing in the queue</b><span>Share a link to stash from any app, or paste one on the Home tab.</span></div></div>`;
  if (c.wide()) { el.classList.add('split'); const d = document.createElement('div'); d.className = 'dpane'; el.appendChild(d) }
  $('.mini9', el).onclick = () => $('.view', root).scrollTo({ top: 0, behavior: reduced() ? 'auto' : 'smooth' });
  $('.view', el).addEventListener('scroll', mini, { passive: true });
  render(true);
  tick = setInterval(() => { updSpot(); mini() }, 1000);
}
export function unmount() { clearInterval(tick); if (detail) { job.unmount(); detail = null } }
export function update(arg) { sel = arg ? +arg : null; if (ctx.wide()) showDetail(); else if (sel) ctx.go('job/' + sel, true) }
export function back() { return detail && job.back ? job.back() : false }
export function jobs() {
  // Edge closes: a download leaving the big card finishes there first, then the card steps down.
  const now = store.top();
  for (const j of now) {
    const was = prevStates.get(j.id);
    if (was && (was === 'running' || was === 'downloaded') && j.state === 'done' && !finishing.has(j.id)) finishEdge(j);
    prevStates.set(j.id, j.state);
  }
  if (!finishing.size) render(); else updSpot();
  if (detail) job.jobs();
}

/* ---- what goes where ---- */
function groups() {
  const all = store.top().map(vm), pri = all.some(o => o.pri && ['wait', 'run'].includes(o.st));
  const spot = all.filter(o => o.st === 'run' || o.st === 'saving' || (pri && o.st === 'wait' && (o.pri || o.bytes > 0)))
    .map(o => ({ ...o, held: pri && !o.pri && !o.live && o.st === 'wait' }))
    .sort((a, b) => (b.pri - a.pri) || (a.live - b.live) || (a.held - b.held) || a.id - b.id);
  const inSpot = new Set(spot.map(o => o.id));
  return {
    spot,
    now: all.filter(o => o.st === 'paused'),
    needs: all.filter(o => o.st === 'fail' || o.st === 'canceled'),
    next: all.filter(o => o.st === 'wait' && !inSpot.has(o.id)).sort((a, b) => a.id - b.id),
    done: all.filter(o => o.st === 'done').sort((a, b) => (b.j.updated || 0) - (a.j.updated || 0)),
  };
}

/* ---- the big card ---- */
const spNum = o => o.live ? `<span class="live">${fmtT(o.secs)}</span>` : o.pl && o.items ? `${o.items.saved}<span>/${o.items.total}</span>` : o.st === 'saving' ? `100<span>%</span>` : `${Math.floor(o.p * 100)}<span>%</span>`;
const spSmall = o => o.live ? 'LIVE' : o.pl ? 'VIDEOS' : o.held ? 'WAITING' : o.st === 'saving' ? 'SAVING' : 'DONE';
const spMeta = o => o.live ? '<span class="live">● Recording</span>' : o.held ? '<span>Waits for the first one</span>' : `<span>${speedText(o.sp)}</span>${o.bytes ? `<span>${size(o.bytes)}</span>` : ''}<span>${miniFolder(14)} ${esc(o.fold)}</span>`;
const spChip = (o, n) => o.pri ? `<span class="chip pri">${IC.bolt} DOING THIS FIRST</span>` : `<span class="chip">${n > 1 ? n + ' DOWNLOADING · ' : ''}${esc((o.pl ? 'PLAYLIST' : o.site || '').toUpperCase())}</span>`;
const sbo = o => !o.pl && !o.live && !o.pri && !o.held && o.st === 'run' ? `<span class="sbo" data-pri="${o.id}" role="button" aria-label="Do it now">${BOLT}</span>` : '';
const pz = (o, inner) => `<div class="pz lead ${o.live ? 'lv lv9' : ''}" data-sid="${o.id}" style="--p:${o.live ? 1 : o.p}" role="button" tabindex="0" aria-label="${esc(o.t)}, open its page"><span class="bg" style="background:${o.bg};background-size:cover"></span><span class="gl"></span>${inner}<span class="hl"><i></i></span><svg class="rim" aria-hidden="true"></svg></div>`;
const lead = (o, n) => `${spChip(o, n)}<div class="num"><small>${spSmall(o)}</small><div class="n">${spNum(o)}</div></div><div class="dt"><b>${esc(o.t)}</b><div class="m">${spMeta(o)}</div></div>`;
const line = o => `<div class="ol ${o.held ? 'held' : ''} ${o.live ? 'lvr' : ''}" data-sid="${o.id}" style="--p:${o.live ? 1 : o.p}" role="button" tabindex="0"><span class="orb" style="background:${o.bg};background-size:cover"></span><span class="ot"><b>${esc(o.t)}</b>${o.held ? '<small>Waits for the first one</small>' : `<span class="m7">${o.live ? '<span class="live">● Recording</span>' : `<span>${speedText(o.sp)}</span>${o.bytes ? `<span>${size(o.bytes)}</span>` : ''}<span>${miniFolder(14)} ${esc(o.fold)}</span>`}</span><span class="hl2"><i></i></span>`}</span><span class="on">${o.live ? `<span class="live">${fmtT(o.secs)}</span>` : o.pl && o.items ? `${o.items.saved}/${o.items.total}` : Math.floor(o.p * 100) + '%'}</span>${sbo(o)}</div>`;
function spotHTML(a) { if (!a.length) return ''; const [L, ...rest] = a; return `<div class="lk8w sd9-shadow"><div class="spot2 lines">${pz(L, lead(L, a.length))}${rest.length ? `<div class="others">${rest.map(line).join('')}</div>` : ''}</div></div>` }

/* ---- rows ---- */
function rowHTML(o, kind) {
  let cls = kind, m, right = '', big = '—';
  if (kind === 'fail') { m = `<span class="m">${esc(o.st === 'canceled' ? 'Canceled' : short(o.j.error) || 'Stopped')}</span>`; right = `<span class="act rt" data-act="retry" role="button">Retry</span>`; big = '!'; cls = o.st === 'canceled' ? 'wait' : 'fail' }
  else if (kind === 'paused') { m = `<span class="m">Paused<span>·</span><span class="mono">${Math.floor(o.p * 100)}%</span></span>`; right = `<span class="act" data-act="resume" role="button">Resume</span>`; big = Math.floor(o.p * 100) + '%'; cls = 'wait' }
  else if (kind === 'wait') { m = `<span class="m">Waiting${o.bytes ? `<span>·</span><span class="mono">${size(o.bytes)}</span>` : ''}</span>`; right = `<span class="act bo pill" data-act="now" role="button" aria-label="Do it now">${BOLT}Do it now</span><span class="grip" aria-hidden="true">${GRIP}</span>` }
  else { m = `<span class="m">${miniFolder(15)} ${esc(o.fold)}${o.bytes ? `<span>·</span><span class="mono">${size(o.bytes)}</span>` : ''}<span>·</span>${agoText(o.j.updated)}</span>`; big = '✓' }
  return `<div class="row ${cls}" data-id="${o.id}" style="--p:0"><div class="hd" role="button" tabindex="0"><span class="th cv" style="background:${o.bg}"><span class="ok">${OK}</span></span><span class="tx"><b>${esc(o.t)}</b>${m}<div class="pb"><i></i></div></span><span class="bigp mono">${big}</span>${right}</div><div class="ex"></div></div>`;
}
const short = e => { e = String(e || '').split('\n')[0]; return e.length > 80 ? e.slice(0, 78) + '…' : e };
const sec = (t, n) => `<div class="sec"><span>${t}</span><span>${n}</span></div>`;

function render(first) {
  const v = $('.view', root); if (!v) return;
  const g = groups(), y = v.scrollTop, all = store.top();
  const nq = all.filter(j => ['queued', 'running', 'paused', 'downloaded'].includes(j.state)).length, nd = all.filter(j => j.state === 'done' && today(j.updated)).length;
  const anyRun = all.some(j => ['queued', 'running'].includes(j.state) && !j.live), anyPaused = all.some(j => j.state === 'paused');
  const sig = g.spot.map(o => o.id + ':' + o.held + o.pri + o.st).join();
  v.innerHTML = `<div class="hdr"><div class="tt"><h4>Queue</h4><small>${nq} in queue · ${nd} done today</small></div>${anyRun || anyPaused ? `<span class="rb pa" role="button" tabindex="0" aria-label="${anyRun ? 'Pause all' : 'Resume all'}">${anyRun ? PAUSE : PLAY}</span>` : ''}${g.done.length ? '<span class="rb cd" role="button" tabindex="0">Clear done</span>' : ''}</div>
  <div class="body">${spotHTML(g.spot)}
  ${g.now.length ? sec('Now', g.now.length) + `<div class="list">${g.now.map(o => rowHTML(o, 'paused')).join('')}</div>` : ''}
  ${g.needs.length ? sec('Needs you', g.needs.length) + `<div class="list">${g.needs.map(o => rowHTML(o, 'fail')).join('')}</div>` : ''}
  ${g.next.length ? sec('Up next', g.next.length) + `<div class="list">${g.next.map(o => rowHTML(o, 'wait')).join('')}</div>` : ''}
  ${g.done.length ? sec('Done · today', g.done.length) + `<div class="list">${g.done.map(o => rowHTML(o, 'done')).join('')}</div>` : ''}</div>`;
  v.scrollTop = y;
  $('.empty', root).classList.toggle('on', store.ready && !all.length);
  bind(v); drawRims(v);
  // Push in: a new lead (Do it now, or the next after a finish) comes in from just above and pushes the lines down.
  const leadId = g.spot[0]?.id ?? '';
  if (!first && lastSpot && sig !== lastSpot && leadId && lastSpot.split(',')[0].split(':')[0] != leadId) {
    anim($('.pz.lead', v), [{ opacity: 0, transform: 'translateY(-12px)' }, { opacity: 1, transform: 'none' }], { duration: 420, easing: EASE_IN });
    $$('.others .ol', v).forEach((e, i) => anim(e, [{ transform: 'translateY(-10px)', opacity: .4 }, { transform: 'none', opacity: 1 }], { duration: 380, delay: 60 + i * 50, easing: EASE_IN, fill: 'backwards' }));
  }
  lastSpot = sig;
  mini();
  if (ctx.wide()) showDetail();
}

function bind(v) {
  const on = (e, fn) => { e.onclick = fn; e.onkeydown = ev => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); fn(ev) } } };
  const pa = $('.rb.pa', v); if (pa) on(pa, pauseAll);
  const cd = $('.rb.cd', v); if (cd) on(cd, clearDone);
  $$('[data-sid]', v).forEach(e => on(e, ev => { if (ev.target.closest('[data-pri]')) return; openJob(+e.dataset.sid) }));
  $$('[data-pri]', v).forEach(e => on(e, ev => { ev.stopPropagation(); act(+e.dataset.pri, 'now') }));
  $$('.row', v).forEach(r => {
    const id = +r.dataset.id;
    on($('.hd', r), ev => { const a = ev.target.closest('[data-act]'); if (a) { ev.stopPropagation(); act(id, a.dataset.act) } else openJob(id) });
  });
}
function openJob(id) { if (ctx.wide()) { sel = id; history.replaceState(null, '', '#/job/' + id); showDetail() } else ctx.go('job/' + id) }
async function act(id, a) {
  try { const r = await ctx.host.control(id, a); store.put(r); if (a === 'now') toast('Doing it now. The other downloads wait for it.') } catch (e) { toast(e.message) }
}
async function pauseAll() {
  const all = store.top(), run = all.filter(j => ['queued', 'running'].includes(j.state) && !j.live);
  const list = run.length ? run : all.filter(j => j.state === 'paused');
  for (const j of list) { try { store.put(await ctx.host.control(j.id, run.length ? 'pause' : 'resume')) } catch (e) { toast(e.message); break } }
}
async function clearDone() {
  for (const j of store.top().filter(j => j.state === 'done')) { try { store.put(await ctx.host.control(j.id, 'remove')) } catch (e) { toast(e.message); break } }
}

/* ---- the Long tail dotted edge (artifact rounds 7 and 8) ---- */
function rrPath(w, h, r, o) { const x0 = o, y0 = o, x1 = w - o, y1 = h - o; r = Math.min(r, (h - 2 * o) / 2); return `M${x0 + r} ${y0} H${x1 - r} A${r} ${r} 0 0 1 ${x1} ${y0 + r} V${y1 - r} A${r} ${r} 0 0 1 ${x1 - r} ${y1} H${x0 + r} A${r} ${r} 0 0 1 ${x0} ${y1 - r} V${y0 + r} A${r} ${r} 0 0 1 ${x0 + r} ${y0}` }
function drawRims(r) {
  $$('.pz', r).forEach(z => {
    const s = $('svg.rim', z); if (!s) return; const w = z.offsetWidth, h = z.offsetHeight; if (!w) return;
    const rad = z.classList.contains('band') ? Math.min(14, h / 2 - 2) : 22;
    s.setAttribute('viewBox', `0 0 ${w} ${h}`); s.innerHTML = `<path d="${rrPath(w, h, rad, 1.2)}" fill="none"/>`;
    const P = s.firstChild, L = P.getTotalLength(), n = Math.floor(L / DC.sp); let o = '';
    for (let i = 0; i < n; i++) { const q = P.getPointAtLength(i / n * L); o += `<circle class="dd" cx="${q.x.toFixed(1)}" cy="${q.y.toFixed(1)}" r="${DC.r}"/>` }
    s.innerHTML = `<g class="sd">${o}</g>`; s._n = n; updZone(z, parseFloat(z.style.getPropertyValue('--p')) || 0);
  });
}
function updZone(z, p) {
  z.style.setProperty('--p', p); const s = $('svg.rim', z); if (!s || !s._n) return;
  const n = s._n, k = Math.floor(p * n), live = p > 0 && p < 1;
  [...$('g.sd', s).children].forEach((e, i) => {
    let cls = 'dd', r = DC.r, o = '';
    if (i < k) { const b = k - 1 - i; cls = 'dd on'; if (live && b < DC.T) { const f = 1 - b / DC.T; r = DC.r * (1 + f * DC.g); o = (DC.body + (1 - DC.body) * f).toFixed(2); if (!b) cls += ' hd2' } else o = p >= 1 ? '' : String(DC.body) }
    e.setAttribute('class', cls); e.setAttribute('r', r.toFixed(2)); e.style.opacity = o;
  });
}
function updSpot() {
  const v = $('.view', root); if (!v) return;
  for (const o of groups().spot) {
    $$(`[data-sid="${o.id}"]`, v).forEach(e => {
      if (finishing.has(o.id)) return;
      if (e.classList.contains('pz')) { updZone(e, o.live ? 1 : o.p); const n = $('.n', e); if (n) n.innerHTML = spNum(o); const m = $('.dt .m', e); if (m) m.innerHTML = spMeta(o) }
      else { e.style.setProperty('--p', o.live ? 1 : o.p); const on = $(':scope>.on', e); if (on) on.innerHTML = o.live ? `<span class="live">${fmtT(o.secs)}</span>` : Math.floor(o.p * 100) + '%' }
    });
  }
}
// Edge closes: the edge fills its last bit and glows once, the number turns into Saved, then it steps down.
async function finishEdge(j) {
  const z = $(`.pz[data-sid="${j.id}"]`, root);
  if (!z || reduced()) return;
  finishing.add(j.id);
  updZone(z, 1);
  const n = $('.n', z), sm = $('.num small', z); if (n) n.innerHTML = 'Saved'; if (sm) sm.textContent = 'DONE';
  anim($('svg.rim', z), [{ opacity: 1 }, { opacity: .55 }, { opacity: 1 }], { duration: 700, easing: 'ease-in-out' });
  await new Promise(r => setTimeout(r, 1100));
  await anim(z, [{ opacity: 1, transform: 'none' }, { opacity: 0, transform: 'translateY(6px)' }], { duration: 300, easing: 'cubic-bezier(.4,0,1,1)', fill: 'forwards' }).finished;
  finishing.delete(j.id); lastSpot = ''; render();
  const nl = $('.pz.lead', root); if (nl) anim(nl, [{ opacity: 0 }, { opacity: 1 }], { duration: 260, easing: 'ease-out' });
}

/* ---- slim bar: All running. At most two balls, then +N ---- */
function mini() {
  const v = $('.view', root), m = $('.mini9', root), z = v && $('.pz.lead', v); if (!m) return;
  if (!z) { m.classList.remove('on'); return }
  const run = groups().spot, L = run[0];
  const orb = o => `<span class="orb10" style="background:${o.bg};background-size:cover"></span>`;
  const key = run.map(o => o.id).join();
  if (m._k !== key) { m._k = key; m.innerHTML = `<div class="cd"><span class="st12">${run.slice(0, 2).map(orb).join('')}${run.length > 2 ? `<span class="orb10 more12">+${run.length - 2}</span>` : ''}</span><b>${run.length} downloading<small>${esc(L.t)}</small></b><span class="n"></span></div>` }
  m.classList.toggle('lv', !!L.live);
  const n = $('.n', m), num = $('.num .n', z); if (n && num) n.innerHTML = num.innerHTML;
  const r = z.getBoundingClientRect(), t = v.getBoundingClientRect().top;
  m.classList.toggle('on', r.bottom < t + 90);
}

/* ---- wide screens: list and detail ---- */
function showDetail() {
  const d = $('.dpane', root); if (!d) return;
  const g = groups(), id = sel && store.get(sel) ? sel : (g.spot[0]?.id ?? g.next[0]?.id ?? g.done[0]?.id ?? null);
  if (detail === id) return;
  if (detail != null) job.unmount();
  detail = id;
  d.innerHTML = '';
  if (id == null) { d.innerHTML = '<div class="dempty">Pick a download to see it here.</div>'; return }
  const el = document.createElement('div'); el.className = 'dscr'; d.appendChild(el);
  job.mount(el, String(id), { ...ctx, embedded: true, go: p => { if (p === 'queue') { sel = null; detail = null; showDetail() } else ctx.go(p) } });
}
