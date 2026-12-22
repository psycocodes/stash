// Home: the arrow, its dots and one bar. No name on this page.
import { $, IC, esc, anim, toast, marble, site, EASE_IN } from './util.js';
import { store } from './store.js';
import { paint, homeDots } from './draw.js';
import { goLabel, videoInList, shortLink, TIP_URL } from './logic.js';

// The bar's text outlives the page, so turning the phone or a look at the Queue never loses a pasted link.
let raw = '', found = null, choice = 'one', info = null;
const COFFEE_AT = 50;
// Three public posts to try the app with, until something is stashed from this page.
const TRIES = [['YouTube video', 'https://www.youtube.com/watch?v=jNQXAC9IVRw'], ['Instagram post', 'https://www.instagram.com/p/BQ0eAlwhDrw/'], ['X post', 'https://x.com/SpaceX/status/1732824684683784516']];
let root, ctx, from = null, busy = false, seq = 0, timer = 0, pend = null;
const LOGO = `<svg aria-hidden="true" viewBox="0 0 84 102"><rect x="34.4" y="0.4" width="15.2" height="15.2" fill-opacity="0.85" style="--r:0"/><rect x="34.4" y="17.6" width="15.2" height="15.2" fill-opacity="1" style="--r:1"/><rect x="34.4" y="34.8" width="15.2" height="15.2" fill-opacity="1" style="--r:2"/><rect x="0.0" y="52.0" width="15.2" height="15.2" fill-opacity="0.88" style="--r:3"/><rect x="34.4" y="52.0" width="15.2" height="15.2" fill-opacity="1" style="--r:3"/><rect x="68.8" y="52.0" width="15.2" height="15.2" fill-opacity="0.88" style="--r:3"/><rect x="17.2" y="69.2" width="15.2" height="15.2" fill-opacity="1" style="--r:4"/><rect x="34.4" y="69.2" width="15.2" height="15.2" fill-opacity="1" style="--r:4"/><rect x="51.6" y="69.2" width="15.2" height="15.2" fill-opacity="1" style="--r:4"/><rect x="34.4" y="86.4" width="15.2" height="15.2" fill-opacity="1" style="--r:5"/></svg>`;

export function mount(el, arg, c, came) {
  root = el; ctx = c; busy = false; from = c.from; c.from = null;
  el.classList.add('s-home');
  el.innerHTML = `<canvas aria-hidden="true"></canvas><div class="dock"><div class="coffee" hidden><p><b>${ctx.settings.saves} saves with stash</b><small>It is free. A coffee keeps it going.</small></p><button type="button">Not now</button><a href="${TIP_URL}" target="_blank" rel="noopener">Buy me a coffee</a></div><div class="tries" hidden><span>Try one</span>${TRIES.map(([l], i) => `<button type="button" data-t="${i}">${l}</button>`).join('')}</div><form class="hbar" autocomplete="off" novalidate><input type="text" inputmode="url" enterkeyhint="go" aria-label="Paste a link" placeholder="Paste a link" spellcheck="false" autocapitalize="off"><button class="go" type="submit">Paste</button></form><div class="pv" hidden></div><p class="hnote" role="status"></p></div>`;
  const cv = $('canvas', el);
  if (from) { const b = cv.getBoundingClientRect(), a = document.getElementById('app').getBoundingClientRect(); from = { ...from, x: from.x - (b.left - a.left), y: from.y - (b.top - a.top) } }
  paint(cv, dots);
  const inp = $('input', el);
  inp.value = raw;
  inp.oninput = () => set(inp.value, false);
  inp.onpaste = e => {
    // Read the text ourselves: a one line field would join links on separate lines into one broken link.
    const t = e.clipboardData?.getData('text'); if (!t) return;
    e.preventDefault();
    const v = inp.value, a = inp.selectionStart ?? v.length, b = inp.selectionEnd ?? v.length;
    set(v.slice(0, a) + t + v.slice(b), true);
  };
  inp.onkeydown = e => { if (e.key === 'Escape' && raw) { e.preventDefault(); clear() } };
  $('.tries', el).onclick = e => { const b = e.target.closest('[data-t]'); if (b) set(TRIES[+b.dataset.t][1], true) };
  $('.coffee button', el).onclick = $('.coffee a', el).onclick = () => { ctx.save({ coffeeNo: true }).then(draw).catch(e => toast(e.message)) }; // asked once, whatever the answer
  $('form', el).onsubmit = e => { e.preventDefault(); submit() };
  $('.pv', el).onclick = e => { const v = e.target.closest('[data-v]')?.dataset.v; if (v) { choice = v; preview(); $(`.pv [data-v="${v}"]`, root)?.focus() } };
  draw(); if (raw) lookup(0);
  // Home's bar opens only on the way from the Vault; after first run it rises in once.
  const dock = $('.dock', el);
  if (from) anim(dock, [{ opacity: 0, transform: 'translateY(16px)' }, { opacity: 1, transform: 'none' }], { duration: 560, delay: 560, easing: EASE_IN, fill: 'backwards' });
  else if (came === 'vault' && ctx.cls === 'phone') {
    // An open search is this bar already; else the Vault's round button grows into it.
    if (!ctx.barOpen) anim($('.hbar', el), [{ clipPath: 'inset(0 0 0 calc(100% - 61px) round 31px)' }, { clipPath: 'inset(0 0 0 0 round 31px)' }], { duration: 460, easing: EASE_IN });
    anim($('.go', el), [{ opacity: 0, transform: 'scale(.5)' }, { opacity: 1, transform: 'none' }], { duration: 260, easing: EASE_IN });
    anim($('.hbar input', el), [{ opacity: 0 }, { opacity: 1 }], { duration: 200, delay: 120, fill: 'backwards' });
  }
}
export function unmount() { clearTimeout(timer); seq++ }
export function relayout() { }
/** The popup took the links: the bar is free again. */
export function jobs() { if (pend && store.top().some(j => !pend.has(j.id))) { pend = null; tried(); set('', true) } }
export function back() { if (!raw) return false; clear(); return true }

function dots(x, W, H, t) {
  if (H < 260) return; // the keyboard is up in a short window: the bar is all there is room for
  const c = ctx.cls, wide = c === 'wide', short = !wide && (c === 'short' || W > H);
  const [k, R] = short ? [.8, 165] : wide ? [1.5, 260] : c === 'medium' ? [1.25, 215] : [1, 170];
  homeDots(x, W, H, t, { cx: W / 2, cy: wide ? H / 2 : short ? H / 2 - 52 : H * .44, R, k, start: from ? 'bloom' : 'idle', from });
}

function clear() { set('', true); $('input', root).focus() }
function set(text, fromPaste) {
  raw = text.replace(/\s*[\r\n]+\s*/g, ' '); if (fromPaste) raw = raw.trim();
  found = null; note('');
  const inp = $('input', root); if (inp.value !== raw) inp.value = raw;
  draw(); lookup(fromPaste ? 0 : 150);
}
/** Asks the engine which links are in the text. It never touches the network. */
function lookup(wait) {
  const my = ++seq, text = raw; clearTimeout(timer);
  if (!text.trim()) return;
  timer = setTimeout(async () => {
    try { const r = await ctx.host.links(text); if (my !== seq) return; found = r.links || []; draw() } catch (e) { if (my === seq) note(e.message) }
  }, wait);
}
/** The bar's button: the word Paste while it is empty, then the logo. */
function draw() {
  if (!root.isConnected) return;
  const go = $('.go', root), n = found?.length || 0;
  const tip = !raw && ctx.settings.saves >= COFFEE_AT && !ctx.settings.coffeeNo;
  $('.coffee', root).hidden = !tip; $('.tries', root).hidden = tip || !!raw || !firstTime();
  go.classList.toggle('arrow', !!raw);
  go.innerHTML = raw ? LOGO : 'Paste';
  go.setAttribute('aria-label', raw ? goLabel(n) : 'Paste');
  note(n > 1 ? n + ' links' : '');
  preview();
}
function firstTime() { try { return !localStorage.getItem('stash.tries.done') } catch { return true } }
function tried() { try { localStorage.setItem('stash.tries.done', '1') } catch { } }
function note(t) { const e = $('.hnote', root); if (e) e.textContent = t }

/** A tray above the bar, never over it: what is about to be stashed and where it goes. */
function preview() {
  const pv = $('.pv', root), l = ctx.host.kind !== 'android' && raw && found?.length ? found : null;
  if (!l) { pv.hidden = true; return }
  pv.hidden = false;
  if (l.length > 1) { pv.innerHTML = `<b>${l.length} links</b><ul>${l.map(x => `<li><b>${esc(site(x.url))}</b><span>${esc(shortLink(x.url))}</span></li>`).join('')}</ul>`; return }
  const { url } = l[0];
  if (info?.url !== url) { info = { url }; choice = 'one'; look(info) }
  const list = videoInList(url), where = info.folder === undefined ? '' : `, goes to ${info.folder ?? ctx.info?.folder ?? 'Downloads/stash'}`;
  pv.innerHTML = `<div class="one"><span class="pic" style="background:${marble(url)}"></span><span class="tx"><b>${esc(info.title || shortLink(url))}</b><small>${info.kind === 'playlist' && !list ? 'Playlist, ' : ''}${esc(site(url))}${esc(where)}</small></span></div>${list ? `<div class="seg2" role="group" aria-label="What to stash"><button type="button" data-v="one" aria-pressed="${choice === 'one'}">Just this video</button><button type="button" data-v="all" aria-pressed="${choice === 'all'}">Whole playlist</button></div>` : ''}`;
  if (info.thumbnail) {
    const img = Object.assign(new Image(), { className: 'pic', alt: '', referrerPolicy: 'no-referrer' });
    img.onload = () => pv.querySelector('span.pic')?.replaceWith(img); img.src = info.thumbnail;
  }
}
/** Title and picture come from the site, the folder from the rules. Either may fail: the address still shows. */
async function look(mine) {
  const still = () => info === mine && root.isConnected;
  const route = async type => { try { const r = await ctx.host.route(mine.url, type); if (still()) { mine.folder = r.folder; preview() } } catch { } };
  route();
  try { const p = await ctx.host.probe(mine.url); if (!still()) return; Object.assign(mine, { title: p.title, thumbnail: p.thumbnail, kind: p.kind }); preview(); if (p.kind) route(p.kind) } catch { }
}

async function submit() {
  if (busy) return;
  const go = $('.go', root), inp = $('input', root);
  if (!raw.trim()) {
    let t = '';
    try { t = ((await ctx.host.clipboard()) || '').trim() } catch { }
    if (t) return set(t, true);
    inp.focus(); return note('Nothing to paste. Type a link.');
  }
  busy = true; go.classList.add('wait'); go.setAttribute('aria-disabled', 'true'); note('');
  try {
    if (!found) found = (await ctx.host.links(raw)).links || [];
    if (!found.length) { draw(); return note('There is no link in that text.') }
    if (ctx.host.kind === 'android') { pend = new Set(store.top().map(j => j.id)); await ctx.host.sheet(raw); return }
    const body = found.length > 1 ? { text: raw } : { url: found[0].url };
    if (found.length === 1 && videoInList(found[0].url)) body.playlist = choice === 'all';
    const r = await ctx.host.submit(body), jobs = r.jobs || (r.job ? [r.job] : []), skipped = r.skipped || [];
    if (!jobs.length) return note(skipped.length > 1 ? 'stash does not support these links.' : 'stash does not support this link.');
    for (const j of jobs) store.put(j);
    raw = ''; found = null; info = null; tried();
    ctx.note = skipped.length ? skipped : null;
    ctx.sound('stash');
    ctx.say(jobs.length + skipped.length > 1 ? `Stashed ${jobs.length} links${skipped.length ? `, ${skipped.length} ${skipped.length > 1 ? 'links' : 'link'} skipped` : ''}` : 'Stashed');
    ctx.go('queue');
  } catch (e) { toast(e.message) }
  finally { busy = false; go.classList.remove('wait'); go.removeAttribute('aria-disabled') }
}
