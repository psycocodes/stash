// Download page. While it works: title, ring and marble, number, steps, strip, where it goes, buttons.
// Finished: the notched ticket. A playlist keeps dots with a ring and lists its items.
import { $, $$, IC, sv, esc, anim, reduced, toast, header, size, fmtT, marble, EASE_IN, EASE_OUT, TYPE_COLOUR } from './util.js';
import { store } from './store.js';
import { vm, miniFolder, folderPath, speedText, pictureOf, paintPic } from './model.js';
import { failure, putOff, playlistRow, captionsNote, shortLink, stagesOf, STAGES } from './logic.js';

const SVGNS = 'http://www.w3.org/2000/svg';
const T9 = [['open', 'Open', IC.play], ['share', 'Share', IC.share], ['vault', 'Folder', IC.folder], ['link', 'Link', IC.open]];
const GLYPH = { video: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M10.5 9.5v5l4-2.5z" fill="currentColor"/>', audio: '<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>', photo: '<rect x="3.5" y="4.5" width="17" height="15" rx="3"/><circle cx="9" cy="10" r="1.8"/><path d="M4 17.5l5-5 4 4 2.5-2.5 4.5 4.5"/>', gif: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><text x="12" y="14.4" font-size="6.4" text-anchor="middle" fill="currentColor" stroke="none" font-family="Geist" font-weight="600">GIF</text>', playlist: '<path d="M4 7h11M4 12h11M4 17h7"/><path d="M16.5 14.5v5l4.5-2.5z" fill="currentColor"/>', captions: '<rect x="3.5" y="5.5" width="17" height="13" rx="3"/><path d="M7 11h4M13 11h4M7 14.5h7"/>' };
const COPY = sv('<rect x="9" y="9" width="11" height="11" rx="2.5"/><path d="M15 5.5A1.5 1.5 0 0 0 13.5 4h-8A1.5 1.5 0 0 0 4 5.5v8A1.5 1.5 0 0 0 5.5 15"/>', 1.8, 14);
let root, ctx, id, mode = '', raf = 0, T = 0, last = 0, ask = null, lastState = '', thumbUrl = null, alive = false, first = true, hue = 0;

const replay = () => { if (document.hidden || !alive) return; root.classList.remove('in15-slide'); void root.offsetWidth; root.classList.add('in15-slide') };
export function mount(el, arg, c) {
  root = el; ctx = c; id = +arg; mode = ''; lastState = ''; ask = null; alive = true; first = true; hue = 0;
  el.classList.add('s-dp', 'in15-slide');
  el.style.cssText += ';--ds14:1.15px;--dg14:20px;--da14:.07;--cz14:1px;--tt15:-1.5deg';
  el.innerHTML = '<div class="pg" id="pg"></div>';
  el.onclick = e => {
    if (e.target.closest('[data-h=back]')) return ctx.go('queue', true);
    const b = e.target.closest('[data-a]'); if (b) act(b.dataset.a, b);
  };
  draw();
  document.addEventListener('visibilitychange', replay);
  raf = requestAnimationFrame(frame);
}
export function unmount() { alive = false; document.removeEventListener('visibilitychange', replay); cancelAnimationFrame(raf); if (thumbUrl) URL.revokeObjectURL(thumbUrl); thumbUrl = null }
export function update(arg) { if (+arg === id) return replay(); unmount(); mount(root, arg, ctx) }
export function jobs() { draw() }
export function back() { return false }

const kindOf = o => o.live ? 'live' : o.pl ? 'playlist' : 'video';
/** Saved with nothing left to say: a playlist with failed items stays on its page. */
const finished = o => o.st === 'done' && !(o.pl && o.items?.failed);
const stopped = o => o.st === 'fail' || o.st === 'canceled' || (o.pl && o.st === 'done' && !!o.items?.failed);
// The wide layout has the list beside the page, so there is nothing to go back to.
const head = () => ctx.embedded ? '' : header({ back: true });

function draw() {
  const pg = $('#pg', root); if (!pg) return;
  const j = store.get(id);
  if (!j) { if (store.ready) { mode = 'gone'; pg.className = 'pg'; pg.innerHTML = `${head()}<p class="gone">This download is not in the queue any more.</p>` } return }
  const o = vm(j), k = kindOf(o), m = finished(o) ? 'result' : 'page';
  const before = lastState; lastState = j.state;
  if (m === 'result' && mode === 'page' && before && before !== 'done') { if (!reduced()) return void settle(o, k) }
  if (m !== mode) { mode = m; m === 'result' ? renderResult(o) : renderPage(o, k); return }
  if (m !== 'page') return;
  if (pg.dataset.sig !== sig(o)) renderPage(o, k); else upd(o, k);
  if (before !== 'failed' && j.state === 'failed') failAnim();
  if (before === 'failed' && j.state !== 'failed') retryAnim();
}
const sig = o => [o.st, o.live, o.pl, o.t, o.fold, o.j.error_code, o.j.attempts >= 3, o.items?.failed, !!o.j.thumbnail, ask].join('|');

/* ---- the page while it works ---- */
const WAIT = { run: 'Starting', wait: 'Waiting for its turn', saving: 'Saving', done: 'Saved' };
const DOING = { details: 'Reading the page', video: 'Getting the picture', audio: 'Getting the sound', joining: 'Joining picture and sound', saving: 'Saving' };
function buttons(o, k) {
  const b = (t, a, c = '') => `<button type="button" class="${c}" data-a="${a}">${t}</button>`;
  if (o.pl && stopped(o) && o.items?.failed) return b(`Retry the ${o.items.failed} that failed`, 'retry', 'pri') + b('Remove', 'remove', 'sm');
  if (o.st === 'fail' || o.st === 'canceled') {
    const act = o.pl ? playlistRow(o.j).act : failure(o.j, ctx.host.kind === 'web').act;
    if (act === 'remove') return b('Remove', 'remove', 'pri');
    return (act === 'open' ? b('Open link', 'openlink', 'pri') : act === 'folder' ? b('Choose folder', 'folder', 'pri') : b('Retry', 'retry', 'pri')) + b('Remove', 'remove', 'sm');
  }
  if (k === 'live') return b('Stop and keep', 'keep', 'pri') + (ask === 'discard' ? b('Discard? Tap again', 'discard', 'ask') : b('Discard', 'discard', 'dg'));
  if (o.st === 'saving') return '';
  return (o.st === 'paused' ? b('Resume', 'resume', 'pri') : b('Pause', 'pause')) + (ask === 'cancel' ? b('Cancel? Tap again', 'cancel', 'ask') : b('Cancel', 'cancel', 'dg'));
}
function why(o) {
  if (o.st === 'canceled') return '<div class="err">You canceled it.</div>';
  if (o.pl && o.items?.failed && o.st === 'done') return '';
  const f = failure(o.j, ctx.host.kind === 'web'), line = o.pl && f.code === 'internal' ? playlistRow(o.j).line : f.long;
  return `<div class="err">${esc(line)}${f.detail ? `<small>${esc(f.detail)}</small>` : ''}</div>`;
}
function renderPage(o, k) {
  const pg = $('#pg', root), wasEmpty = !pg.innerHTML, bad = stopped(o), had = pg.contains(document.activeElement) ? document.activeElement.dataset.a : null;
  pg.className = 'pg ' + (bad ? 'fail ' : '') + (o.st === 'paused' ? 'paused ' : '') + (k === 'live' ? 'live' : '') + (k === 'playlist' ? ' list' : '');
  pg.dataset.sig = sig(o);
  const strip = l => `<div><small>${l}</small><b data-s="${l}"></b></div>`;
  const stripH = `<div class="strip">${(k === 'live' ? ['So far', 'Speed', 'Ends'] : ['Speed', 'Left', 'Size']).map(strip).join('')}</div>`;
  const steps = k === 'video' && !bad ? `<div class="stp" id="stp">${stagesOf(o.j).map(s => `<span>${STAGES[s]}</span>`).join('')}</div>` : '';
  const sub = o.pl ? [o.site, 'playlist', o.items?.total ? o.items.total + ' items' : ''].filter(Boolean).join(', ') : [o.site, k === 'live' ? 'live' : o.fmt, o.total && k !== 'live' ? size(o.total) : ''].filter(Boolean).join(' · ');
  pg.innerHTML = `${head()}
<div class="jt"><h3>${esc(o.t)}</h3><div class="sub">${esc(sub)}</div></div>
<div class="rw"><div class="rgslot" id="rgs"></div><button type="button" class="mid b4-${k === 'live' ? 'orbit' : 'still'}" data-a="marble" aria-label="${o.j.thumbnail ? 'Spin the marble' : 'Change the marble colour'}"><span class="ball"></span></button></div>
<div class="big"><div class="pc" id="pc"></div><div class="cap" id="cap"></div></div>${steps}
${bad ? why(o) : stripH}
<dl class="kv"><div><dt>Saves to</dt><dd>${miniFolder(18)} ${esc(o.fold)}</dd></div><div><dt>Link</dt><dd><button type="button" data-a="copy" aria-label="Copy link"><span>${esc(shortLink(o.url))}</span>${COPY}</button></dd></div></dl>
${k === 'playlist' ? '<ol class="kids"></ol>' : ''}
<div class="btns">${buttons(o, k)}</div>`;
  paintPic($('.ball', pg), pictureOf(o.j, ctx.host, () => alive && draw()), o.bg);
  mountRing(o, k); upd(o, k);
  if (had) $(`[data-a="${had}"]`, pg)?.focus();
  if (first && wasEmpty && !ctx.embedded) anim(pg, [{ transform: 'translateX(28px)', opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 340, easing: EASE_IN });
  first = false;
}
function mountRing(o, k) {
  const slot = $('#rgs', root); slot.innerHTML = '';
  const sz = 236, c = sz / 2, s = document.createElementNS(SVGNS, 'svg');
  s.setAttribute('viewBox', `0 0 ${sz} ${sz}`); s.classList.add('rg'); s.setAttribute('aria-hidden', 'true'); slot.appendChild(s);
  const el = (tag, at) => { const e = document.createElementNS(SVGNS, tag); for (const a in at) e.setAttribute(a, at[a]); s.appendChild(e); return e };
  const dot = (x, y, r, cls) => el('circle', { cx: x.toFixed(1), cy: y.toFixed(1), r, class: cls });
  if (k === 'live') { // Clock: 60 ticks, one a second, sweeping round once a minute
    const R = sz * .42, ticks = [];
    for (let i = 0; i < 60; i++) { const a = -Math.PI / 2 + i / 60 * Math.PI * 2, L = i % 5 ? 6 : 12; ticks.push(el('path', { d: `M${(c + (R - L) * Math.cos(a)).toFixed(1)} ${(c + (R - L) * Math.sin(a)).toFixed(1)} L${(c + R * Math.cos(a)).toFixed(1)} ${(c + R * Math.sin(a)).toFixed(1)}`, class: 'sg tk' + (i % 5 ? '' : ' hr') })) }
    slot._rg = { style: 'clock', T: ticks }; return;
  }
  if (k === 'playlist') { // a dot per video outside, one ring of dots for the whole playlist inside
    const n = Math.max(1, store.children(o.id).length || o.items?.total || 1), inn = [], out = [];
    for (let i = 0; i < 72; i++) { const a = -Math.PI / 2 + i / 72 * Math.PI * 2; inn.push(dot(c + 86 * Math.cos(a), c + 86 * Math.sin(a), 1.6, 'k')) }
    for (let i = 0; i < n; i++) { const a = -Math.PI / 2 + i / n * Math.PI * 2; out.push(dot(c + 104 * Math.cos(a), c + 104 * Math.sin(a), Math.min(3.8, 200 / n), 't')) }
    slot._rg = { style: 'dual', inn, out }; return;
  }
  // Ripple: the classic dot ring, and the field around it ripples outward as data comes in
  const R = 90, D = [], K = [];
  for (let y = 4; y < sz; y += 7) for (let x = 4 + ((y / 7) % 2) * 3.5; x < sz; x += 7) { const d = Math.hypot(x - c, y - c); if (d < c - 3 && d > R + 9) D.push({ e: dot(x, y, .8, 'f'), d }) }
  for (let i = 0; i < 48; i++) { const a = -Math.PI / 2 + i / 48 * Math.PI * 2; K.push({ e: dot(c + R * Math.cos(a), c + R * Math.sin(a), 3.4, 'k') }) }
  slot._rg = { style: 'ripple', D, K, R };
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
  const put = (l, v) => { const e = $(`[data-s="${l}"]`, root); if (e) e.textContent = v };
  pc.className = 'pc'; cap.className = 'cap';
  if (k === 'live') { pc.innerHTML = `<span class="rec"></span>${fmtT(o.secs)}`; cap.textContent = o.st === 'run' ? 'Recording' : o.st === 'paused' ? 'Paused' : WAIT[o.st] || ''; put('So far', size(o.bytes)); put('Speed', speedText(o.sp)); put('Ends', 'With stream'); return }
  put('Speed', speedText(o.sp)); put('Left', o.left ? fmtT(o.left) : '—');
  if (k === 'playlist') {
    const kids = store.children(o.id), it = o.items || { total: kids.length, saved: kids.filter(c => c.state === 'done').length, failed: kids.filter(c => c.state === 'failed').length };
    const run = kids.filter(c => c.state === 'running').length, over = o.st === 'done' || o.st === 'fail';
    pc.innerHTML = `${it.saved}<small>/${it.total || '…'}</small>`;
    cap.textContent = over ? `${it.saved} of ${it.total} saved` : o.st === 'paused' ? 'Paused' : `${run} downloading${it.failed ? `, ${it.failed} failed` : ''}`;
    put('Size', size(o.bytes)); listKids(kids, over); return;
  }
  if (o.st === 'fail' || o.st === 'canceled') { pc.innerHTML = `${Math.floor(o.p * 100)}<small>%</small>`; pc.className = 'pc r'; cap.textContent = o.bytes ? `Stopped, kept ${size(o.bytes)}` : 'Stopped'; return }
  const all = stagesOf(o.j), si = o.st === 'saving' ? all.length - 1 : all.indexOf(o.j.stage);
  $$('#stp span', root).forEach((s, i) => { s.className = i < si ? 'd' : i === si ? 'r' : ''; if (i === si) s.setAttribute('aria-current', 'step'); else s.removeAttribute('aria-current') });
  pc.innerHTML = o.st === 'saving' ? '100<small>%</small>' : `${Math.floor(o.p * 100)}<small>%</small>`;
  cap.textContent = o.st === 'paused' ? `Paused at ${Math.floor(o.p * 100)}%` : DOING[o.j.stage] || putOff(o.j) || WAIT[o.st] || '';
  put('Size', o.total ? `${Math.round(o.bytes / 1e6)}/${size(o.total)}` : size(o.bytes));
}
/** The playlist's items: in order while it runs, the failed ones first once it is over. */
function listKids(kids, over) {
  const ol = $('.kids', root); if (!ol) return;
  const state = c => c.state === 'done' ? 'Saved' : c.state === 'failed' ? failure(c, ctx.host.kind === 'web').short : c.state === 'running' ? Math.floor((c.progress || 0) * 100) + '%' : c.state === 'paused' ? 'Paused' : 'Waiting';
  const rows = kids.map((c, i) => ({ c, i }));
  if (over) rows.sort((a, b) => (b.c.state === 'failed') - (a.c.state === 'failed'));
  const html = rows.map(({ c, i }) => `<li class="${c.state === 'failed' ? 'bad' : ''}"><i>${i + 1}</i><b>${esc(c.title || shortLink(c.url))}</b><span>${esc(state(c))}</span></li>`).join('');
  if (ol._h !== html) { ol._h = html; ol.innerHTML = html }
}

/* ---- the result: Notched ticket ---- */
export function mediaOf(j) { const p = (j.paths || [])[0] || (j.files || [])[0] || '', e = p.split('.').pop().toLowerCase(); return j.kind === 'playlist' ? 'playlist' : /^(mp3|m4a|aac|opus|ogg|flac|wav)$/.test(e) ? 'audio' : /^(jpg|jpeg|png|webp|avif|heic)$/.test(e) ? 'photo' : e === 'gif' ? 'gif' : /^(srt|vtt|ass)$/.test(e) ? 'captions' : 'video' }
function renderResult(o) {
  const pg = $('#pg', root), j = o.j, kind = mediaOf(j), col = TYPE_COLOUR[kind];
  const ext = o.pl ? '' : ((j.paths || [])[0] || '').split('.').pop().toUpperCase();
  const when = new Date((j.updated || Date.now() / 1000) * 1000).toTimeString().slice(0, 5);
  const took = j.updated && j.created ? fmtT(j.updated - j.created) : '—';
  const sizeText = b => o.pl && o.items ? `${o.items.total} items, ${size(b)}` : size(b);
  const rows = [['Size', sizeText(o.bytes)], ['Format', [ext, o.fmt].filter(Boolean).join(' · ')], ['Took', took], ['Saved to', `${miniFolder(13)} ${esc(o.fold)}`]];
  const art = `<span class="fa13" style="color:${col}"><svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${GLYPH[kind]}</svg><em>${esc(ext || kind.toUpperCase())}</em></span>`;
  const cc = captionsNote(j.missing_subtitles);
  pg.className = 'pg done'; pg.dataset.sig = '';
  pg.innerHTML = `<i class="field" aria-hidden="true"></i>${head()}
<div class="res r11 r13 th-frame"><div class="cw13"><div class="tk12 nt n13"><div class="h13 fm">${art}<i class="grain" aria-hidden="true"></i></div><div class="nb13"><b>${esc(o.t)}</b><small>${esc(o.site)} · ${when}</small></div><div class="tear"></div><dl>${rows.map(([a, b]) => `<dt>${a}</dt><dd>${b}</dd>`).join('')}</dl></div>${cc ? `<p class="cc">${esc(cc)}</p>` : ''}<div class="tq13">${T9.map(([a, l, i]) => `<button type="button" data-a="${a}"><i>${i}</i>${l}</button>`).join('')}</div></div></div>`;
  const t = $('.tk12.nt', pg), tr = t && $('.tear', t); if (tr) t.style.setProperty('--ny', (tr.offsetTop + 1) + 'px');
  const picture = u => { const h = u && alive && $('.h13.fm', pg); if (h) { paintPic(h, u, ''); $('.fa13', h)?.remove() } };
  // The engine keeps no byte count for a finished job: read the saved files' sizes from the Vault.
  if (!o.bytes && (j.paths || []).length) {
    const dirs = [...new Set(j.paths.map(p => p.split('/').slice(0, -1).join('/')))];
    Promise.all(dirs.map(d => ctx.host.vault(d).catch(() => null))).then(vs => {
      const want = new Set(j.paths), n = vs.flatMap(v => v ? v.files : []).filter(f => want.has(f.path)).reduce((a, f) => a + (f.size || 0), 0);
      const dd = alive && n ? $$('dt', pg).find(x => x.textContent === 'Size') : null; if (dd) dd.nextElementSibling.textContent = sizeText(n);
    });
  }
  if (j.thumbnail) picture(pictureOf(j, ctx.host, () => alive && mode === 'result' && picture(pictureOf(j, ctx.host))));
  else if (j.paths?.[0]) Promise.resolve(ctx.host.thumb?.({ path: j.paths[0] })).then(u => { if (!u) return; if (!alive) return URL.revokeObjectURL(u); thumbUrl = u; picture(u) }).catch(() => { });
}

/* ---- finishing and failing, quietly ---- */
async function settle(o, k) {
  mode = 'settling';
  const pg = $('#pg', root), b = $('.btns', pg); if (b) b.classList.add('off');
  const s = $('#rgs svg', root); if (s) anim(s, [{ opacity: 1 }, { opacity: .28 }], { duration: 420, fill: 'forwards', easing: 'ease-out' });
  const ball = $('.rw .mid .ball', root); if (ball) { anim(ball, [{ filter: 'none' }, { filter: 'brightness(.45)' }], { duration: 380, fill: 'forwards' }); const ck = document.createElement('span'); ck.className = 'ck4s'; ck.innerHTML = IC.check; ball.parentElement.appendChild(ck); anim(ck, [{ opacity: 0 }, { opacity: 1 }], { duration: 320, delay: 200, fill: 'backwards' }) }
  const cap = $('#cap', root); if (cap) cap.textContent = k === 'live' ? 'Kept ' + fmtT(o.secs) : 'Saved to ' + o.fold;
  const pc = $('#pc', root); if (pc && k === 'video') pc.innerHTML = '100<small>%</small>';
  await new Promise(r => setTimeout(r, 1000));
  if (!alive || mode !== 'settling') return;
  await anim(pg, [{ opacity: 1 }, { opacity: 0 }], { duration: 200, easing: EASE_OUT, fill: 'forwards' }).finished;
  mode = 'result'; renderResult(vm(store.get(id) || o.j)); pg.getAnimations().forEach(a => a.cancel());
}
function failAnim() {
  const e = $('.err', root); if (e) anim(e, [{ opacity: 0, transform: 'translateY(12px)' }, { opacity: 1, transform: 'none' }], { duration: 340, easing: EASE_IN, fill: 'backwards' });
}
function retryAnim() { const pc = $('#pc', root); if (pc) anim(pc, [{ color: '#FF8A80' }, { color: '#f2f2f0' }], { duration: 650, easing: 'ease-out' }) }

/* ---- actions ---- */
async function copy(url) { try { await navigator.clipboard.writeText(url); toast('Link copied') } catch { toast(url) } }
async function act(a, el) {
  const j = store.get(id);
  if (!j) return;
  if (a === 'marble') {
    const ball = $('.ball', el);
    if (j.thumbnail) anim(ball, [{ transform: 'rotate(0)' }, { transform: 'rotate(360deg)' }], { duration: 900, easing: EASE_IN });
    else paintPic(ball, '', marble(j.url + ++hue));
    return;
  }
  if (a === 'copy' || a === 'link') return copy(j.url);
  if (a === 'openlink') { if (/^https?:/i.test(j.url)) window.open(j.url, '_blank', 'noopener'); return }
  const path = (j.paths || [])[0];
  if (a === 'open') { if (!path) return toast('The file is not there'); try { await ctx.host.open(path) } catch (e) { toast(e.message) } return }
  if (a === 'share') {
    // The file where the app can share it, the link everywhere else.
    try { if (path && ctx.host.shareFile) return await ctx.host.shareFile(path) } catch { }
    try { if (navigator.share) await navigator.share({ title: j.title || '', url: j.url }); else await copy(j.url) } catch { }
    return;
  }
  if (a === 'vault') return ctx.go('vault/' + folderPath(j));
  if ((a === 'cancel' || a === 'discard') && ask !== a) { ask = a; draw(); setTimeout(() => { if (alive && ask === a) { ask = null; draw() } }, 3000); return }
  ask = null;
  try {
    if (a === 'folder') { const r = await ctx.host.chooseFolder(); if (!r) return; store.put(await ctx.host.control(id, 'retry')); return }
    const map = { pause: 'pause', resume: 'resume', cancel: 'cancel', discard: 'cancel', keep: 'stop', retry: 'retry', remove: 'remove' };
    store.put(await ctx.host.control(id, map[a]));
    if (a === 'remove' && !ctx.embedded) ctx.go('queue', true);
    else if (a === 'remove') ctx.go('queue');
  } catch (e) { toast(e.message) }
}

function frame(now) {
  if (!alive) return;
  raf = requestAnimationFrame(frame);
  const dt = Math.min(.05, (now - (last || now)) / 1000); last = now; T += dt;
  if (mode !== 'page' || reduced() || document.hidden) return;
  const j = store.get(id); if (!j || j.state !== 'running') return;
  const o = vm(j); setRing(o, kindOf(o), o.p);
}
