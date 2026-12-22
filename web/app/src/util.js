// Small helpers shared by every screen.
export const $ = (s, r = document) => r.querySelector(s);
export const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const calm = matchMedia('(prefers-reduced-motion: reduce)');
/** The system setting, or Settings > Less motion. */
export const reduced = () => calm.matches || document.documentElement.classList.contains('less');
export const EASE_IN = 'cubic-bezier(.2,.8,.2,1)';
export const EASE_OUT = 'cubic-bezier(.4,0,1,1)';
export const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
export const sm = (a, b, x) => { x = Math.max(0, Math.min(1, (x - a) / (b - a))); return x * x * (3 - 2 * x) };
export const mix = (a, b, k) => a.map((v, i) => Math.round(v + (b[i] - v) * k));
export const wait = ms => new Promise(r => setTimeout(r, ms));

/** Web Animations, skipped under reduced motion. */
export function anim(el, frames, opts) {
  if (!el || reduced()) return { finished: Promise.resolve(), cancel() {} };
  return el.animate(frames, opts);
}

export const sv = (p, sw = 1.8, w = 20) => `<svg width="${w}" height="${w}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${p}</svg>`;

export const IC = {
  paste: sv('<rect x="6" y="4.5" width="12" height="16" rx="2.5"/><path d="M9.5 4.5V3.8c0-.7.5-1.3 1.2-1.3h2.6c.7 0 1.2.6 1.2 1.3v.7M9.5 11h5M9.5 14.5h5"/>'),
  dl: sv('<path d="M12 4v11M7 10.5l5 5 5-5M5 19.5h14"/>', 2.2, 18),
  link: sv('<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>', 1.8, 14),
  back: sv('<path d="M15 5l-7 7 7 7"/>'),
  more: sv('<circle cx="5.5" cy="12" r="1.2" fill="currentColor"/><circle cx="12" cy="12" r="1.2" fill="currentColor"/><circle cx="18.5" cy="12" r="1.2" fill="currentColor"/>'),
  play: sv('<path d="M8 5.5v13l10.5-6.5z" fill="currentColor"/>', 1.8, 22),
  share: sv('<path d="M12 15V4M8 8l4-4 4 4M5 12v6a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-6"/>'),
  folder: sv('<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>'),
  open: sv('<path d="M14 5h5v5M19 5l-8 8M17 14v4a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1h4"/>'),
  pause: sv('<path d="M9 6v12M15 6v12"/>', 2, 16),
  bolt: '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M13.5 2 4.5 13.5h6.5l-1 8.5 9-11.5h-6.5z"/></svg>',
  check: sv('<path d="M5 12.5l4.5 4.5L19 7.5"/>', 2.8, 14),
  x: sv('<path d="M6 6l12 12M18 6L6 18"/>', 2, 16),
  retry: sv('<path d="M20 11a8 8 0 1 0-2.3 6.3M20 5v6h-6"/>', 2, 16),
  undo: sv('<path d="M9 5L4 10l5 5M4 10h10a5 5 0 0 1 0 10h-3"/>', 2, 18),
  resume: sv('<path d="M8 5.5v13l10.5-6.5z" fill="currentColor"/>', 1.8, 14),
};

/** Bytes as the artifacts write them: 212 MB, 1.4 GB, 48 KB. */
export function size(b) {
  if (!b) return '0 MB';
  if (b >= 1e9) return (b / 1e9).toFixed(1) + ' GB';
  if (b >= 1e6) return Math.round(b / 1e6) + ' MB';
  if (b >= 1e3) return Math.round(b / 1e3) + ' KB';
  return b + ' B';
}
export function fmtT(s) {
  s = Math.max(0, Math.round(s));
  const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60, x = s % 60;
  return (h ? h + ':' + String(m).padStart(2, '0') : m) + ':' + String(x).padStart(2, '0');
}
/** The site a link comes from, without www. */
export function site(url) {
  try { return new URL(url).hostname.replace(/^(www|m|mobile)\./, '') } catch { return '' }
}
export const hash = t => [...String(t)].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7 * 977 + 1);

// A ball needs a picture; the engine sends none yet, so balls get a quiet two-tone marble from the link.
const MARBLES = ['linear-gradient(150deg,#ff7a59,#a23c8f)', 'linear-gradient(150deg,#2fd6a0,#1a6fb0)', 'linear-gradient(150deg,#ff8a5e,#7c3aed)',
  'linear-gradient(150deg,#7fa8ff,#2a3a8a)', 'linear-gradient(150deg,#ffc466,#b0502a)', 'linear-gradient(150deg,#b08cff,#3a2a7a)'];
export const marble = key => MARBLES[hash(key) % MARBLES.length];

/** Type colours from DESIGN.md. */
export const TYPE_COLOUR = { video: '#ff6b5e', audio: '#5fd39a', photo: '#7fa8ff', gif: '#ffc466', playlist: '#b08cff', captions: '#d8d2c4' };

/** One message at a time, above the tab bar. `sub` is a second line; `open` makes the whole message a button; `icon` leads it. */
export function toast(msg, { sub = '', icon = '', open = null, ms = open ? 5000 : 2600 } = {}) {
  let t = $('#toast');
  if (!t) { t = document.createElement('div'); t.id = 'toast'; t.setAttribute('role', 'status'); document.getElementById('app').appendChild(t) }
  const b = document.createElement(open ? 'button' : 'span'); const p = document.createElement('span'); p.textContent = msg;
  if (sub) p.appendChild(Object.assign(document.createElement('small'), { textContent: sub }));
  if (icon) { b.className = 'ic'; b.innerHTML = icon }
  b.appendChild(p);
  if (open) { b.type = 'button'; b.onclick = () => { t.classList.remove('on'); open() } }
  t.replaceChildren(b); t.classList.add('on');
  clearTimeout(t._t); t._t = setTimeout(() => t.classList.remove('on'), ms);
}

/** A sheet from the bottom (a dialog with the rail). The browser traps focus, closes on Escape and gives focus back. */
export function sheet(label, html) {
  const d = document.createElement('dialog'); d.className = 'sheet'; d.setAttribute('aria-label', label); d.innerHTML = html;
  document.getElementById('app').appendChild(d); d.showModal();
  d.addEventListener('close', () => d.remove());
  d.addEventListener('click', e => { if (e.target === d) d.close() });
  return d;
}

/** The one header every page but Home has. `buttons`: {a, label, icon?, off?}; no icon shows the label as a pill. */
export const header = ({ title = '', count = '', back = false, buttons = [] }) => `<header class="top">${back ? `<button class="tb" type="button" data-h="back" aria-label="Back">${IC.back}</button>` : ''}<div class="tt">${title ? `<h1>${esc(title)}</h1>` : ''}${count ? `<small>${esc(count)}</small>` : ''}</div>${buttons.map(b => `<button class="tb${b.icon ? '' : ' txt'}" type="button" data-h="${b.a}"${b.icon ? ` aria-label="${esc(b.label)}"` : ''}${b.off ? ' disabled' : ''}>${b.icon || esc(b.label)}</button>`).join('')}</header>`;
