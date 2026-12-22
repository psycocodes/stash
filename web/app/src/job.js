// Download page: the artifact's decided pages. Every page slides in. Video: Ripple ring, Still ball, Settle finish.
// Playlist: dots plus a total ring. Live: Clock ring, Moon ball, Tape stops. Failing: one shake, then the note slides up;
// Retry: Glow back. Result: the Notched ticket at -1.5 deg with Slide up, Full frame, four square tiles, plain still dots "Yours".
import { $, $$, IC, sv, esc, anim, reduced, toast, EASE_IN, EASE_OUT, TYPE_COLOUR } from './util.js';
import { store } from './store.js';
import { vm, miniFolder, folderPath, speedText, size, fmtT } from './model.js';

const SVGNS = 'http://www.w3.org/2000/svg';
const IC2 = { share: IC.share, folder: sv('<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>'), link: IC.open };
const T9 = [['open', 'Open', IC.play], ['share', 'Share', IC2.share], ['vault', 'Folder', IC2.folder], ['link', 'Link', IC2.link]];
const GLYPH = { video: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M10.5 9.5v5l4-2.5z" fill="currentColor"/>', audio: '<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>', photo: '<rect x="3.5" y="4.5" width="17" height="15" rx="3"/><circle cx="9" cy="10" r="1.8"/><path d="M4 17.5l5-5 4 4 2.5-2.5 4.5 4.5"/>', gif: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><text x="12" y="14.4" font-size="6.4" text-anchor="middle" fill="currentColor" stroke="none" font-family="Geist" font-weight="600">GIF</text>', playlist: '<path d="M4 7h11M4 12h11M4 17h7"/><path d="M16.5 14.5v5l4.5-2.5z" fill="currentColor"/>', captions: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M7 11h4M13 11h4M7 14.5h7"/>' };
let root, ctx, id, mode = '', raf = 0, T = 0, last = 0, ask = null, lastState = '', thumbUrl = null, alive = false, first = true;

export function mount(el, arg, c) {
  root = el; ctx = c; id = +arg; mode = ''; lastState = ''; ask = null; alive = true; first = true;
  el.classList.add('s-dp', 'in15-slide');
  el.style.cssText += ';--ds14:1.15px;--dg14:20px;--da14:.07;--cz14:1px;--tt15:-1.5deg';
  el.innerHTML = '<div class="pg" id="pg"></div>';
  draw();
  raf = requestAnimationFrame(frame);
}
export function unmount() { alive = false; cancelAnimationFrame(raf); if (thumbUrl) URL.revokeObjectURL(thumbUrl); thumbUrl = null }
export function update(arg) { if (+arg !== id) { unmount(); mount(root, arg, ctx) } }
export function jobs() { draw() }
export function back() { return false }

function kindOf(o) { return o.live ? 'live' : o.pl ? 'playlist' : 'video' }
function draw() {
  const pg = $('#pg', root); if (!pg) return;
  const j = store.get(id);
  if (!j) { if (store.ready) { pg.className = 'pg'; pg.innerHTML = `${head('Gone')}<div class="res"><p style="color:var(--t3);margin-top:40px">This download is not in the queue any more.</p></div>` ; bindHead() } return }
  const o = vm(j), k = kindOf(o), m = o.st === 'done' ? 'result' : 'page';
  if (m === 'result' && mode === 'page' && lastState && lastState !== 'done' && !reduced()) { lastState = 'done'; settle(o, k); return }
  if (o.st === 'fail' && lastState && lastState !== 'failed' && mode === 'page') { lastState = j.state; renderPage(o, k); failAnim(); return }
  if (lastState === 'failed' && j.state !== 'failed' && mode === 'page') { lastState = j.state; renderPage(o, k); retryAnim(); return }
  lastState = j.state;
  if (m !== mode) { mode = m; m === 'result' ? renderResult(o, k) : renderPage(o, k); return }
  if (m === 'page') { if (pg.dataset.sig !== sig(o)) renderPage(o, k); else upd(o, k) }
}
const sig = o => [o.st, o.live, o.pl, o.t, o.fold, ask].join('|');
function head(st, cls = '') { return `<div class="jh"><span class="rb" data-a="back" role="button" tabindex="0" aria-label="Back">${IC.back}</span><span class="st ${cls}" id="stl">${st}</span><span class="rb" data-a="more" role="button" tabindex="0" aria-label="Copy the link">${IC.more}</span></div>` }
function bindHead() {
  const pg = $('#pg', root);
  $$('[data-a]', pg).forEach(e => { e.onclick = () => act(e.dataset.a); e.onkeydown = ev => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); act(e.dataset.a) } } });
}

/* ---- the page while it works ---- */
const LBL = { run: 'Downloading', wait: 'Waiting', paused: 'Paused', saving: 'Saving', fail: 'Stopped', canceled: 'Canceled', done: 'Saved' };
function stepIdx(o) { if (o.st === 'saving') return 3; if (o.st === 'done') return 5; if (!o.bytes) return 0; return o.p < .72 ? 1 : 2 }
function renderPage(o, k) {
  const pg = $('#pg', root), wasEmpty = !pg.innerHTML;
  pg.className = 'pg ' + (o.st === 'fail' || o.st === 'canceled' ? 'fail ' : '') + (o.st === 'paused' ? 'paused ' : '') + (k === 'live' ? 'live' : '');
  pg.dataset.sig = sig(o);
  const steps = k === 'video' ? `<div class="stp" id="stp">${['Details', 'Picture', 'Sound', 'Joining', 'Saving'].map(s => `<span>${s}</span>`).join('')}</div>` : '';
  const strip = (l, v, w) => `<div><small>${l}</small><b class="${w ? 'w' : ''}" data-s="${l}">${v}</b></div>`;
  const stripH = k === 'live' ? `<div class="strip">${strip('So far', size(o.bytes))}${strip('Speed', '')}${strip('Ends', 'With stream', 1)}</div>`
    : k === 'playlist' ? `<div class="strip">${strip('Speed', '')}${strip('Left', '')}${strip('Running', '', 1)}</div>`
      : `<div class="strip">${strip('Speed', '')}${strip('Left', '')}${strip('Size', '')}</div>`;
  const fail = o.st === 'fail' || o.st === 'canceled';
  const b = (t, a, c = '') => `<span class="${c}" data-a="${a}" role="button" tabindex="0">${t}</span>`;
  const btns = fail ? b('Retry', 'retry', 'pri') + b('Copy link', 'copy')
    : k === 'live' ? b('Stop and keep', 'keep', 'pri') + (ask === 'discard' ? b('Discard? Tap again', 'discard', 'ask') : b('Discard', 'discard', 'dg'))
      : o.st === 'saving' ? b('Pause', 'x') + b('Cancel', 'x', 'dg')
        : (o.st === 'paused' ? b('Resume', 'resume', 'pri') : b('Pause', 'pause')) + (ask === 'cancel' ? b('Cancel? Tap again', 'cancel', 'ask') : b('Cancel', 'cancel', 'dg'));
  const sub = [o.site, k === 'live' ? 'live' : o.fmt, o.total && k !== 'live' ? size(o.total) : ''].filter(Boolean).join(' · ');
  pg.innerHTML = `${head(k === 'live' && o.st === 'run' ? 'Recording' : LBL[o.st] || '', k === 'live' ? 'live' : fail ? 'fail' : '')}
 <div class="jt"><h3>${esc(o.t)}</h3><div class="sub">${esc(sub)}</div></div>
 <div class="rw"><div class="rgslot" id="rgs"></div><div class="mid b4-${k === 'live' ? 'orbit' : 'still'}"><div class="ball" data-hero style="background:${o.bg};background-size:cover"></div></div></div>
 ${k === 'playlist' ? '<div class="trk" id="trk">Tap a dot to see which video it is</div>' : ''}
 <div class="big"><div class="pc" id="pc"></div><div class="cap" id="cap"></div></div>${steps}
 ${fail ? `<div class="err"><b>${o.st === 'canceled' ? 'You canceled it.' : 'It stopped.'}</b>${esc(o.j.error || 'Retry carries on from where it stopped.')}</div>` : stripH}
 <div class="kv"><span>Saves to</span><span>${miniFolder(18)} ${esc(o.fold)}</span></div><div class="btns">${btns}</div>`;
  mountRing(o, k); upd(o, k); bindHead();
  if (first && !ctx.embedded) { first = false; anim(pg, [{ transform: 'translateX(28px)', opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 340, easing: EASE_IN }) }
  first = false;
}
function mountRing(o, k) {
  const slot = $('#rgs', root); slot.innerHTML = '';
  const sz = 220, c = sz / 2, s = document.createElementNS(SVGNS, 'svg');
  s.setAttribute('viewBox', `0 0 ${sz} ${sz}`); s.setAttribute('width', sz); s.setAttribute('height', sz); s.classList.add('rg'); s.setAttribute('aria-hidden', 'true'); slot.appendChild(s);
  const el = (tag, at) => { const e = document.createElementNS(SVGNS, tag); for (const a in at) e.setAttribute(a, at[a]); s.appendChild(e); return e };
  const dot = (x, y, r, cls) => el('circle', { cx: x.toFixed(1), cy: y.toFixed(1), r, class: cls });
  if (k === 'live') { // Clock: 60 ticks, one a second, sweeping round once a minute
    const R = sz * .4, T = [];
    for (let i = 0; i < 60; i++) { const a = -Math.PI / 2 + i / 60 * Math.PI * 2, L = i % 5 ? 6 : 12; T.push(el('path', { d: `M${(c + (R - L) * Math.cos(a)).toFixed(1)} ${(c + (R - L) * Math.sin(a)).toFixed(1)} L${(c + R * Math.cos(a)).toFixed(1)} ${(c + R * Math.sin(a)).toFixed(1)}`, class: 'sg tk' + (i % 5 ? '' : ' hr') })) }
    slot._rg = { style: 'clock', T }; return;
  }
  if (k === 'playlist') { // Dots + total: a dot per video outside, one ring of dots for the whole playlist inside
    const kids = store.children(o.id), n = Math.max(1, kids.length || o.items?.total || 1), R = 94, inn = [];
    for (let i = 0; i < 72; i++) { const a = -Math.PI / 2 + i / 72 * Math.PI * 2; inn.push(dot(c + 70 * Math.cos(a), c + 70 * Math.sin(a), 1.6, 'k')) }
    const out = []; for (let i = 0; i < n; i++) { const a = -Math.PI / 2 + i / n * Math.PI * 2, e = dot(c + R * Math.cos(a), c + R * Math.sin(a), 3.8, 't'); e.dataset.i = i; e.style.cursor = 'pointer'; e.onclick = () => pickTrack(i); out.push(e) }
    slot._rg = { style: 'dual', inn, out }; return;
  }
  // Ripple: the classic dot ring, and the field around it ripples outward as data comes in
  const R = sz * .34, D = [], K = [];
  for (let y = 4; y < sz; y += 7) for (let x = 4 + ((y / 7) % 2) * 3.5; x < sz; x += 7) { const d = Math.hypot(x - c, y - c); if (d < c - 3 && Math.abs(d - R) > 9) D.push({ e: dot(x, y, .8, 'f'), d }) }
  for (let i = 0; i < 48; i++) { const t = -Math.PI / 2 + i / 48 * Math.PI * 2; K.push({ e: dot(c + R * Math.cos(t), c + R * Math.sin(t), sz * .016, 'k') }) }
  slot._rg = { style: 'ripple', D, K, R };
}
function pickTrack(i) {
  const kids = store.children(id), k = kids[i], t = $('#trk', root); if (!t || !k) return;
  const st = k.state === 'done' ? 'saved' : k.state === 'failed' ? `<span style="color:#ff8a80">failed${k.error ? ': ' + esc(String(k.error).split('\n')[0].slice(0, 60)) : ''}</span>` : k.state === 'running' ? Math.floor((k.progress || 0) * 100) + '%' : 'waiting';
  t.innerHTML = `<b style="color:var(--tx)">${String(i + 1).padStart(2, '0')} · ${esc(k.title || 'Video ' + (i + 1))}</b> · ${st}`;
}
function setRing(o, k, p) {
  const st = $('#rgs', root)?._rg; if (!st) return;
  if (st.style === 'clock') { const sec = Math.floor(o.secs % 60); st.T.forEach((e, i) => e.setAttribute('class', 'sg tk' + (i % 5 ? '' : ' hr') + (i < sec ? ' on' : i === sec && o.st === 'run' ? ' cur' : ''))); return }
  if (st.style === 'dual') {
    const kids = store.children(o.id);
    st.out.forEach((e, i) => { const c = kids[i], cl = !c ? '' : c.state === 'failed' ? 'bad' : c.state === 'done' ? 'on' : c.state === 'running' ? 'cur' : ''; e.setAttribute('class', 't ' + cl) });
    const n = Math.floor(p * st.inn.length); st.inn.forEach((e, i) => e.setAttribute('class', i < n ? 'k on' : i === n && p < 1 && o.st === 'run' ? 'k cur' : 'k')); return;
  }
  const n = p * st.K.length; st.K.forEach((d, i) => d.e.setAttribute('class', i < Math.floor(n + .0001) ? 'k on' : i === Math.floor(n) && p < 1 ? 'k cur' : 'k'));
  if (o.st === 'run' && !reduced()) { const w = T * (1 + Math.min(3, o.sp / 2e6)) * 1.2; st.D.forEach(d => { const ph = Math.sin((Math.abs(d.d - st.R) / 7) - w * 2); d.e.setAttribute('r', (.6 + Math.max(0, ph) * .9).toFixed(2)) }) }
}
function upd(o, k) {
  const pc = $('#pc', root), cap = $('#cap', root); if (!pc) return;
  const p = o.st === 'saving' ? 1 : o.p;
  setRing(o, k, p);
  const S = l => $(`[data-s="${l}"]`, root);
  if (k === 'live') { pc.innerHTML = `<span class="rec"></span>${fmtT(o.secs)}`; cap.textContent = o.st === 'run' ? 'Recording. The ring goes round once a minute.' : LBL[o.st]; if (S('So far')) S('So far').textContent = size(o.bytes); if (S('Speed')) S('Speed').textContent = speedText(o.sp); return }
  if (k === 'playlist') {
    const kids = store.children(o.id), it = o.items || { total: kids.length, saved: kids.filter(c => c.state === 'done').length, failed: kids.filter(c => c.state === 'failed').length };
    const run = kids.filter(c => c.state === 'running').length;
    pc.innerHTML = `${it.saved}<small>/${it.total || '…'}</small>`;
    cap.textContent = o.st === 'saving' ? 'Saving the last ones to ' + o.fold : o.st === 'paused' ? 'Paused' : o.st === 'fail' ? 'Stopped' : `${run} running at once${it.failed ? ' · ' + it.failed + ' failed' : ''}`;
    if (S('Speed')) S('Speed').textContent = speedText(o.sp); if (S('Left')) S('Left').textContent = o.left ? fmtT(o.left) : '—'; if (S('Running')) S('Running').textContent = run + ' at once'; return;
  }
  const si = stepIdx(o); $$('#stp span', root).forEach((s, i) => s.className = i < si ? 'd' : i === si ? 'r' : '');
  if (o.st === 'fail' || o.st === 'canceled') { pc.innerHTML = `${Math.floor(o.p * 100)}<small>%</small>`; pc.className = 'pc r'; cap.className = 'cap r'; cap.textContent = o.bytes ? `Stopped, kept ${size(o.bytes)}` : 'Stopped'; return }
  pc.className = 'pc'; cap.className = 'cap';
  pc.innerHTML = o.st === 'saving' ? '100<small>%</small>' : `${Math.floor(o.p * 100)}<small>%</small>`;
  cap.textContent = o.st === 'paused' ? `Paused at ${Math.floor(o.p * 100)}%` : o.st === 'saving' ? 'Joining picture and sound' : o.st === 'wait' ? 'Waiting for its turn' : ['Reading the page', 'Getting the picture', 'Getting the sound'][Math.min(2, si)];
  if (S('Speed')) S('Speed').textContent = speedText(o.sp);
  if (S('Left')) S('Left').textContent = o.left ? fmtT(o.left) : '—';
  if (S('Size')) S('Size').textContent = o.total ? `${Math.round(o.bytes / 1e6)}/${size(o.total)}` : size(o.bytes);
}

/* ---- the result: Notched ticket ---- */
function mediaOf(j) { const p = (j.paths || [])[0] || (j.files || [])[0] || '', e = p.split('.').pop().toLowerCase(); return /^(mp3|m4a|aac|opus|ogg|flac|wav)$/.test(e) ? 'audio' : /^(jpg|jpeg|png|webp|avif|heic)$/.test(e) ? 'photo' : e === 'gif' ? 'gif' : /^(srt|vtt|ass)$/.test(e) ? 'captions' : j.kind === 'playlist' ? 'playlist' : 'video' }
function renderResult(o, k) {
  const pg = $('#pg', root), j = o.j, kind = mediaOf(j), col = TYPE_COLOUR[kind];
  const ext = ((j.paths || [])[0] || '').split('.').pop().toUpperCase();
  const when = new Date((j.updated || Date.now() / 1000) * 1000).toTimeString().slice(0, 5);
  const took = j.updated && j.created ? fmtT(j.updated - j.created) : '—';
  const rows = [['Size', size(o.bytes)], ['Format', [ext, o.fmt].filter(Boolean).join(' · ')], ['Took', took], ['Saved to', `${miniFolder(13)} ${esc(o.fold)}`]].concat(o.pl && o.items ? [['Failed', `${o.items.failed} of ${o.items.total}`]] : []);
  // A real picture when the file is one; otherwise the frame holds the type's line mark, never a stand-in.
  const art = `<span class="fa13" style="color:${col}"><svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">${GLYPH[kind]}</svg><em>${esc(ext || kind.toUpperCase())}</em></span>`;
  pg.className = 'pg'; pg.dataset.sig = '';
  pg.innerHTML = `${head('Saved')}
 <div class="res r11 r13 th-frame"><i class="dz11 up"></i><div class="cw13"><div class="tk12 nt n13"><div class="h13 fm" style="background:#161616">${art}</div><div class="nb13"><b>${esc(o.t)}</b><small>${esc(o.site)} · ${when} today</small></div><div class="tear"></div><dl>${rows.map(([a, b]) => `<dt>${a}</dt><dd>${b}</dd>`).join('')}</dl></div><div class="tq13">${T9.map(([a, l, i]) => `<span data-a="${a}" role="button" tabindex="0"><i>${i}</i>${l}</span>`).join('')}</div>
 ${o.pl && o.items?.failed ? '<div class="lnk" data-a="retry1" role="button" tabindex="0">Retry the ones that failed</div>' : ''}</div></div>`;
  bindHead();
  const t = $('.tk12.nt', pg), tr = t && $('.tear', t); if (tr) t.style.setProperty('--ny', (tr.offsetTop + 1) + 'px');
  // The engine keeps no byte count for a finished job: read the saved files' sizes from the Vault.
  if (!o.bytes && (j.paths || []).length) {
    const dirs = [...new Set(j.paths.map(p => p.split('/').slice(0, -1).join('/')))];
    Promise.all(dirs.map(d => ctx.host.vault(d).catch(() => null))).then(vs => {
      const want = new Set(j.paths), n = vs.flatMap(v => v ? v.files : []).filter(f => want.has(f.path)).reduce((a, f) => a + (f.size || 0), 0);
      const dd = alive && n ? [...pg.querySelectorAll('dt')].find(x => x.textContent === 'Size') : null; if (dd) dd.nextElementSibling.textContent = size(n);
    });
  }
  if (kind === 'photo' || kind === 'gif') ctx.host.thumb?.({ path: (j.paths || [])[0] }).then(u => { if (!u || !alive) return; thumbUrl = u; const h = $('.h13.fm', pg); if (h) { h.style.background = `#161616 url("${u}") center/cover`; h.innerHTML = '' } });
}

/* ---- finishing and failing, quietly ---- */
async function settle(o, k) {
  const pg = $('#pg', root), b = $('.btns', pg); if (b) b.classList.add('off');
  const s = $('#rgs svg', root); if (s) anim(s, [{ opacity: 1 }, { opacity: .28 }], { duration: 420, fill: 'forwards', easing: 'ease-out' });
  const ball = $('.rw .mid .ball', root); if (ball) { anim(ball, [{ filter: 'none' }, { filter: 'brightness(.45)' }], { duration: 380, fill: 'forwards' }); const ck = document.createElement('span'); ck.className = 'ck4s'; ck.innerHTML = IC.check; ball.parentElement.appendChild(ck); anim(ck, [{ opacity: 0 }, { opacity: 1 }], { duration: 320, delay: 200, fill: 'backwards' }) }
  const cap = $('#cap', root); if (cap) cap.textContent = k === 'live' ? 'Kept ' + fmtT(o.secs) : 'Saved to ' + o.fold;
  const pc = $('#pc', root); if (pc && k === 'video') pc.innerHTML = '100<small>%</small>';
  await new Promise(r => setTimeout(r, 1000));
  if (!alive) return;
  await anim(pg, [{ opacity: 1 }, { opacity: 0 }], { duration: 200, easing: EASE_OUT, fill: 'forwards' }).finished;
  mode = 'result'; renderResult(vm(store.get(id) || o.j), k); pg.getAnimations().forEach(a => a.cancel());
}
function failAnim() {
  const pg = $('#pg', root);
  anim(pg, [{ transform: 'none' }, { transform: 'translateX(-7px)' }, { transform: 'translateX(6px)' }, { transform: 'translateX(-3px)' }, { transform: 'none' }], { duration: 360, easing: 'ease-out' });
  const e = $('.err', pg); if (e) anim(e, [{ opacity: 0, transform: 'translateY(12px)' }, { opacity: 1, transform: 'none' }], { duration: 340, delay: 380, easing: EASE_IN, fill: 'backwards' });
}
function retryAnim() { const pc = $('#pc', root); if (pc) anim(pc, [{ color: '#E5484D' }, { color: '#f2f2f0' }], { duration: 650, easing: 'ease-out' }) }

/* ---- actions ---- */
async function act(a) {
  const j = store.get(id);
  if (a === 'back') { if (ctx.embedded) return ctx.go('queue'); return history.length > 1 ? history.back() : ctx.go('queue', true) }
  if (a === 'more' || a === 'link' || a === 'copy') { if (!j) return; try { await navigator.clipboard.writeText(j.url); toast('Link copied') } catch { toast(j.url) } return }
  if (!j) return;
  const path = (j.paths || [])[0];
  if (a === 'open') { if (!path) return toast('The file is not there'); try { await ctx.host.open(path) } catch (e) { toast(e.message) } return }
  if (a === 'share') { try { if (navigator.share) await navigator.share({ title: j.title || '', url: j.url }); else { await navigator.clipboard.writeText(j.url); toast('Link copied') } } catch { } return }
  if (a === 'vault') return ctx.go('vault/' + folderPath(j));
  if (a === 'x') return;
  if ((a === 'cancel' || a === 'discard') && ask !== a) { ask = a; draw(); setTimeout(() => { if (ask === a) { ask = null; draw() } }, 3000); return }
  ask = null;
  const map = { pause: 'pause', resume: 'resume', cancel: 'cancel', discard: 'cancel', keep: 'stop', retry: 'retry', retry1: 'retry' };
  try { store.put(await ctx.host.control(id, map[a] || a)) } catch (e) { toast(e.message) }
}

function frame(now) {
  if (!alive) return;
  raf = requestAnimationFrame(frame);
  const dt = Math.min(.05, (now - (last || now)) / 1000); last = now; T += dt;
  if (mode !== 'page' || reduced()) return;
  const j = store.get(id); if (!j || j.state !== 'running') return;
  const o = vm(j); setRing(o, kindOf(o), o.p);
}
