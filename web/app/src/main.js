// stash: one static UI for the web app and the Android WebView. It only ever talks to window.stashHost.
import { $, $$, TAB_ICONS, esc, toast } from './util.js';
import { httpHost } from './host-http.js';
import { androidHost } from './host-android.js';
import { store, activeCount } from './store.js';
import * as onboarding from './onboarding.js';
import * as home from './home.js';
import * as queue from './queue.js';
import * as vault from './vault.js';
import * as settings from './settings.js';
import * as job from './job.js';
import * as pair from './pair.js';

const host = window.stashHost = window.StashNative ? androidHost() : httpHost();
const app = $('#app');
export const ctx = { host, settings: null, info: null, layout: 'phone', go, back, refreshNav, wide: () => ctx.layout !== 'phone' && innerWidth >= 900 };

/* ---- layout: phone, tablet portrait, phone landscape, desktop ---- */
function layout() {
  const w = innerWidth, h = innerHeight;
  const l = w > h && h < 520 ? 'land' : w > h && w >= 900 ? 'desk' : w >= 600 ? 'tab' : 'phone';
  const split = w >= 900;
  if (l !== ctx.layout || split !== layout.split || !app.dataset.layout) { ctx.layout = l; layout.split = split; app.dataset.layout = l; if (cur) render(true) }
}

/* ---- routes ---- */
const SCREENS = { home, queue, vault, settings, job };
let cur = null, curKey = '', curEl = null;
function parse() {
  const h = decodeURIComponent(location.hash.replace(/^#\/?/, ''));
  const [name, ...rest] = h.split('/');
  return { name: SCREENS[name] ? name : 'home', arg: rest.join('/') };
}
export function go(path, replace) {
  const h = '#/' + path;
  if (location.hash === h) return render();
  if (replace) history.replaceState(null, '', h); else history.pushState(null, '', h);
  render();
}
export function back() { history.back() }

function render(force) {
  if (!ctx.settings) return;
  let { name, arg } = parse();
  // On wide screens a download page is the detail pane of the Queue.
  if (name === 'job' && ctx.wide()) { name = 'queue' }
  const key = name;
  if (!force && cur && curKey === key && cur.update) { cur.update(arg, parse()); refreshNav(); return }
  if (cur && cur.unmount) cur.unmount();
  const el = document.createElement('div');
  el.className = 'scr';
  const old = curEl;
  app.insertBefore(el, $('.nav', app));
  cur = SCREENS[name]; curKey = key; curEl = el;
  cur.mount(el, arg, ctx, parse());
  if (old) old.remove();
  refreshNav();
}

/* ---- the tab bar: island or flush, rail on landscape and desktop ---- */
const TABS = [['home', 'Home'], ['queue', 'Queue'], ['vault', 'Vault'], ['settings', 'Settings']];
function nav() {
  let n = $('.nav', app);
  if (!n) {
    n = document.createElement('nav'); n.className = 'nav'; n.setAttribute('aria-label', 'stash');
    n.innerHTML = TABS.map(([k, l]) => `<a href="#/${k}" data-k="${k}" aria-label="${l}">${TAB_ICONS[k]}${k === 'queue' ? '<span class="bd" hidden></span>' : ''}</a>`).join('');
    n.addEventListener('click', e => { const a = e.target.closest('a'); if (!a) return; e.preventDefault(); go(a.dataset.k, true) });
    app.appendChild(n);
  }
  return n;
}
export function refreshNav() {
  const n = nav(), { name } = parse(), on = name === 'job' ? 'queue' : name;
  n.classList.toggle('flush', ctx.settings?.tabBar === 'flush');
  app.classList.toggle('flush', ctx.settings?.tabBar === 'flush');
  n.hidden = !!app.dataset.bare;
  $$('a', n).forEach(a => { a.classList.toggle('on', a.dataset.k === on); a.toggleAttribute('aria-current', a.dataset.k === on) });
  const bd = $('.bd', n), c = activeCount();
  bd.hidden = !c; bd.textContent = c;
  bd.parentElement.setAttribute('aria-label', c ? `Queue, ${c} in the queue` : 'Queue');
}

/* ---- Android back: close a sheet, go up a level, else let the system handle it ---- */
window.__stashBack = () => {
  if (cur && cur.back && cur.back()) return true;
  const { name, arg } = parse();
  if (name === 'job') { go('queue', true); return true }
  if (name === 'vault' && arg) { go('vault/' + arg.split('/').slice(0, -1).join('/'), true); return true }
  if (name !== 'home') { go('home', true); return true }
  return false;
};

/* ---- boot ---- */
async function boot() {
  addEventListener('resize', () => { clearTimeout(boot._r); boot._r = setTimeout(layout, 120) });
  layout();
  if (host.kind === 'web' && !host.paired()) return showPair();
  try { ctx.info = await host.info() } catch (e) { if (host.kind === 'web') return showPair(e.message) }
  ctx.settings = await host.settings();
  store.start(host);
  store.sub(() => { refreshNav(); cur && cur.jobs && cur.jobs() });
  addEventListener('popstate', () => render());
  if (!ctx.settings.onboarded) {
    app.dataset.bare = '1'; nav();
    const el = document.createElement('div'); el.className = 'scr'; app.insertBefore(el, $('.nav', app));
    onboarding.mount(el, ctx, async () => {
      ctx.settings = await host.setSettings({ onboarded: true });
      delete app.dataset.bare; curEl = el; cur = { unmount: () => onboarding.unmount() }; curKey = 'onb';
      history.replaceState(null, '', '#/home'); render(true);
    });
    refreshNav();
    return;
  }
  render(true);
}
function showPair(msg) {
  app.dataset.bare = '1';
  const el = document.createElement('div'); el.className = 'scr'; app.appendChild(el);
  pair.mount(el, host, msg, () => { el.remove(); delete app.dataset.bare; boot() });
}
addEventListener('stash:unpaired', () => { if (!$('.s-pair')) { store.stop(); host.unpair?.(); $$('.scr', app).forEach(e => e.remove()); cur = null; showPair('Pair this browser again: the token changed.') } });
boot().catch(e => { console.error(e); toast(e.message || String(e)) });
