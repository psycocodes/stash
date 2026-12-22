// The toolbar popup: item, format, where it goes, button (UX-GUIDE section 5). Page titles and link
// texts are untrusted, so nothing here is built from HTML.
import { connect, route, send, selection, linksFrom, isVideoInPlaylist, rowLine } from './api.js';
const api = globalThis.browser || globalThis.chrome;
const root = document.getElementById('m');

const MARBLES = [['#ff7a59', '#a23c8f'], ['#2fd6a0', '#1a6fb0'], ['#ff8a5e', '#7c3aed'], ['#7fa8ff', '#2a3a8a'], ['#ffc466', '#b0502a'], ['#b08cff', '#3a2a7a']];
const marble = key => `linear-gradient(150deg,${MARBLES[[...key].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7 * 977 + 1) % MARBLES.length]})`;
const site = url => { try { return new URL(url).hostname.replace(/^(www|m|mobile)\./, '') } catch { return '' } };

/** An element; strings become text, never markup. */
function el(tag, props, ...children) {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children.flat().filter(c => c != null && c !== false));
  return e;
}
const button = (label, onclick, props) => el('button', { type: 'button', className: 'go', onclick, ...props }, label);
const show = (...parts) => root.replaceChildren(...parts.filter(Boolean));
const row = (...children) => el('div', { className: 'item' }, ...children);
const lines = (title, sub) => el('div', { className: 'what' }, el('p', { className: 'title' }, title), sub && el('div', { className: 'sub' }, sub));
const addresses = (list, max = list.length) => el('ul', { className: 'links' },
  list.slice(0, max).map(u => el('li', { title: u }, u.replace(/^https?:\/\/(www\.)?/, ''))),
  list.length > max && el('li', {}, `and ${list.length - max} more`));

function choice(name, label, options, value, onchange) {
  return el('div', { className: 'seg', role: 'radiogroup', ariaLabel: label }, options.map(([key, text]) =>
    el('label', {}, el('input', { type: 'radio', name, value: key, checked: key === value, onchange: () => onchange(key) }), el('span', {}, text))));
}

let format = 'default', playlist = false, folder = '';
const FORMATS = [['default', 'Default'], ['best', 'Best'], ['smallest', 'Smallest'], ['audio', 'Audio']];
const formats = onchange => choice('format', 'Format', FORMATS, format, key => { format = key; onchange?.() });
const options = () => { api.runtime.openOptionsPage(); window.close() };

/** A message in the item's place, with the one thing to do about it. */
const message = (title, sub, ...after) => show(row(lines(title, sub)), ...after);
const close = () => button('Close', () => window.close());

function outcome(o, request, fromMenu) {
  const links = request?.target.links || [];
  const again = () => submit(request);
  if (o.state === 'sent') return message(`${o.count} stashed`, o.skipped.length && `${o.skipped.length} skipped`, addresses(o.skipped.map(s => s.url)), close());
  if (o.state === 'refused') {
    const many = o.skipped.length > 1;
    return message(`stash can't use ${many ? 'these links' : 'this link'}.`, o.skipped.length ? rowLine(o.skipped[0].reason) : o.message,
      addresses(o.skipped.length ? o.skipped.map(s => s.url) : links, 4), fromMenu ? button('Try again', again) : close());
  }
  if (o.state === 'nolink') return message('There is no link in what you selected.', null, fromMenu ? button('Try again', start) : close());
  if (o.state === 'unpaired') return message('Connect stash first.', null, button('Connect', options));
  if (o.state === 'token') return message('stash needs a new token.', null, button('Connect', options));
  const retry = button('Try again', request ? again : start);
  if (o.state === 'down') return message('stash is not running.', ['Start ', el('code', {}, 'download serve'), ' on this computer.'],
    links.length === 1 && addresses(links), formats(), retry);
  return message('Something went wrong.', o.message, retry);
}

async function submit(request) {
  request.format = format;
  const go = root.querySelector('button.go');
  if (go) { go.disabled = true; go.classList.add('busy') }
  const o = await send(request);
  if (o.state !== 'sent') return outcome(o, request);
  api.runtime.sendMessage({ sent: o.count }).catch(() => { });
  if (o.skipped.length) return outcome(o, request);
  // Sent from a failure view: its words are no longer true.
  if (go.textContent === 'Try again') root.querySelector('.what').replaceWith(lines(`${o.count} stashed`));
  go.classList.replace('busy', 'done');
  go.textContent = 'Stashed';
  setTimeout(() => window.close(), 1100);
}

function ready(page, links) {
  const where = el('p', { className: 'where' });
  const aim = async () => {
    const r = await route(page.url, format === 'audio' ? 'audio' : format === 'default' ? '' : 'video').catch(() => null);
    const name = r && (r.folder || folder);
    where.replaceChildren(...(name ? ['Goes to ', el('b', {}, name)] : []));
  };
  const request = () => ({ target: { links: links || [page.url] }, playlist });
  const foot = el('div', { className: 'foot' }, links ? el('p', { className: 'where' }) : where, el('button', { type: 'button', className: 'text', onclick: options }, 'Options'));
  if (links) {
    const count = `${links.length} link${links.length > 1 ? 's' : ''}`;
    return show(row(lines(count, addresses(links, 4))), el('button', { type: 'button', className: 'text', onclick: () => ready(page) }, 'This page instead'),
      formats(), foot, button(links.length > 1 ? `stash ${count}` : 'stash', () => submit(request())));
  }
  aim();
  show(row(el('span', { className: 'ball', ariaHidden: 'true', style: `background:${marble(page.url)}` }), lines(page.title || page.url, site(page.url))),
    formats(aim),
    isVideoInPlaylist(page.url) && choice('playlist', 'Playlist', [[false, 'Just this video'], [true, 'Whole playlist']], playlist, v => { playlist = v }),
    foot, button('stash', () => submit(request())));
}

function checking() {
  show(el('div', { className: 'item', role: 'status', ariaLabel: 'Checking' }, el('span', { className: 'ball blank' }), el('div', { className: 'what' }, el('i'), el('i'))),
    el('div', { className: 'blank seg' }), button('stash', null, { disabled: true }));
}

async function start() {
  const slow = setTimeout(checking, 150);
  try {
    const [tab] = await api.tabs.query({ active: true, currentWindow: true });
    const page = { url: tab?.url || '', title: tab?.title || '' };
    if (!/^https?:\/\//i.test(page.url)) return message("stash can't use this page.", 'Open a page with a video, then try again.', close());
    folder = await connect();
    const found = await selection(tab.id);
    const links = found ? linksFrom(found, page.url) : [];
    ready(page, links.length ? links : null);
  } catch (e) {
    if (!e.state) throw e;
    outcome({ state: e.state, message: e.message, skipped: [] });
  } finally { clearTimeout(slow) }
}

// Enter stashes without tabbing to the button.
document.addEventListener('keydown', e => {
  if (e.key === 'Enter' && (e.target === document.body || e.target.type === 'radio')) root.querySelector('button.go:enabled')?.click();
});

// What went wrong from the menu comes first, once.
(async () => {
  const { last } = await api.storage.session.get('last');
  if (!last) return start();
  await api.storage.session.remove('last');
  api.action.setTitle({ title: 'stash' });
  format = last.request?.format || format;
  outcome(last.outcome, last.request, true);
})();
