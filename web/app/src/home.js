// Home: the arrow, its dots and one bar. No name on this page.
import { $, IC, esc, anim, toast, marble, site, EASE_IN } from './util.js';
import { store } from './store.js';
import { paint, homeDots } from './draw.js';
import { goLabel, videoInList, shortLink } from './logic.js';

// The bar's text outlives the page, so turning the phone or a look at the Queue never loses a pasted link.
let raw = '', found = null, choice = 'one', info = null;
let root, ctx, from = null, copied = null, used = '', busy = false, seq = 0, timer = 0;

export function mount(el, arg, c, came) {
  root = el; ctx = c; busy = false; copied = null; from = c.from; c.from = null;
  el.classList.add('s-home');
  el.innerHTML = `<canvas aria-hidden="true"></canvas><div class="dock"><form class="hbar" autocomplete="off" novalidate><span class="slot"></span><input type="text" inputmode="url" enterkeyhint="go" aria-label="Paste a link" spellcheck="false" autocapitalize="off"><button class="go" type="submit">stash</button></form><div class="pv" hidden></div><p class="hnote" role="status"></p></div>`;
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
  $('form', el).onsubmit = e => { e.preventDefault(); submit() };
  $('.slot', el).onclick = e => { const a = e.target.closest('[data-a]')?.dataset.a; if (a === 'copied') submit(); else if (a === 'clear') clear() };
  $('.pv', el).onclick = e => { const v = e.target.closest('[data-v]')?.dataset.v; if (v) { choice = v; preview(); $(`.pv [data-v="${v}"]`, root)?.focus() } };
  draw(); if (raw) lookup(0);
  readClip(); addEventListener('focus', readClip);
  // Home's bar opens only on the way from the Vault; after first run it rises in once.
  const dock = $('.dock', el);
  if (from) anim(dock, [{ opacity: 0, transform: 'translateY(16px)' }, { opacity: 1, transform: 'none' }], { duration: 560, delay: 560, easing: EASE_IN, fill: 'backwards' });
  else if (came === 'vault') anim($('.hbar', el), [{ clipPath: 'inset(0 0 0 82% round 31px)' }, { clipPath: 'inset(0 0 0 0 round 31px)' }], { duration: 380, easing: EASE_IN });
}
export function unmount() { removeEventListener('focus', readClip); clearTimeout(timer); seq++ }
export function relayout() { }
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
async function readClip() {
  let t = '';
  try { t = ((await ctx.host.clipboard()) || '').trim() } catch { }
  let next = null;
  if (t && t !== used) { try { const l = (await ctx.host.links(t)).links; if (l?.length) next = { text: t, links: l } } catch { } }
  if (!root.isConnected) return;
  copied = next; draw();
}

/** The bar: a chip for a copied link or for several pasted ones, and the button's words. */
function draw() {
  if (!root.isConnected) return;
  const slot = $('.slot', root), inp = $('input', root), n = raw ? found?.length || 0 : copied?.links.length || 0;
  const many = !!raw && n > 1, chip = many ? 'many:' + n : !raw && copied ? 'copied:' + copied.text : '';
  if (slot.dataset.k !== chip) {
    slot.dataset.k = chip;
    slot.innerHTML = many ? `<span class="inl multi"><span>${n} links</span><button type="button" data-a="clear" aria-label="Clear">${IC.x}</button></span>`
      : chip ? `<button type="button" class="inl" data-a="copied">${IC.link}<span>${n > 1 ? n + ' copied links' : esc(shortLink(copied.links[0].url))}</span></button>` : '';
  }
  const typing = document.activeElement === inp;
  inp.hidden = many;
  if (many && typing) $('.go', root).focus({ preventScroll: true }); // Enter still stashes
  inp.placeholder = !raw && copied ? 'or type a link' : 'Paste a link';
  $('.go', root).textContent = goLabel(n);
  preview();
}
function note(t) { const n = $('.hnote', root); if (n) n.textContent = t }

/** A tray above the bar, never over it: what is about to be stashed and where it goes. */
function preview() {
  const pv = $('.pv', root), l = raw && found?.length ? found : null;
  if (!l) { pv.hidden = true; return }
  pv.hidden = false;
  if (l.length > 1) { pv.innerHTML = `<b>${l.length} links</b><ul>${l.map(x => `<li><b>${esc(site(x.url))}</b><span>${esc(shortLink(x.url))}</span></li>`).join('')}</ul>`; return }
  const { url } = l[0];
  if (info?.url !== url) { info = { url }; choice = 'one'; look(info) }
  const list = videoInList(url), where = info.folder === undefined ? '' : `, goes to ${info.folder ?? ctx.info?.folder ?? 'Downloads/Stash'}`;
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
  if (!raw.trim() && !copied) return inp.focus();
  busy = true; go.classList.add('wait'); go.setAttribute('aria-disabled', 'true'); note('');
  try {
    let body;
    if (raw.trim()) {
      if (!found) found = (await ctx.host.links(raw)).links || [];
      if (!found.length) { draw(); return note('There is no link in that text.') }
      body = found.length > 1 ? { text: raw } : { url: found[0].url };
      if (found.length === 1 && videoInList(found[0].url)) body.playlist = choice === 'all';
    } else body = copied.links.length > 1 ? { text: copied.text } : { url: copied.links[0].url };
    const r = await ctx.host.submit(body), jobs = r.jobs || (r.job ? [r.job] : []), skipped = r.skipped || [];
    if (!jobs.length) return note(skipped.length > 1 ? 'stash does not support these links.' : 'stash does not support this link.');
    for (const j of jobs) store.put(j);
    used = copied?.text || raw.trim(); raw = ''; found = null; copied = null; info = null;
    ctx.note = skipped.length ? skipped : null;
    ctx.sound('stash');
    ctx.say(jobs.length + skipped.length > 1 ? `Stashed ${jobs.length} links${skipped.length ? `, ${skipped.length} ${skipped.length > 1 ? 'links' : 'link'} skipped` : ''}` : 'Stashed');
    ctx.go('queue');
  } catch (e) { toast(e.message) }
  finally { busy = false; go.classList.remove('wait'); go.removeAttribute('aria-disabled') }
}
