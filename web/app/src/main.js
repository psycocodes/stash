// stash: one static UI for the web app and the Android WebView. It only ever talks to window.stashHost.
import { $, $$, toast, reduced, anim, EASE_IN } from './util.js';
import { layoutOf, contentWidth, transitions, messageFor } from './logic.js';
import { httpHost } from './host-http.js';
import { androidHost } from './host-android.js';
import { store, activeCount } from './store.js';
import { createNav } from './nav.js';
import { tint } from './draw.js';
import { folderName } from './model.js';
import { sound, click, initSound } from './sound.js';
import * as onboarding from './onboarding.js';
import * as home from './home.js';
import * as queue from './queue.js';
import * as vault from './vault.js';
import * as settings from './settings.js';
import * as job from './job.js';
import * as rules from './rules.js';
import * as pair from './pair.js';

// A host already on the window (a development fake) wins; else the Android bridge or the /v1 API.
const host = window.stashHost = window.stashHost || (window.StashNative ? androidHost() : httpHost());
const app = $('#app');
export const ctx = {
  host, settings: null, info: null, cls: 'phone',
  opened: null,     // the download the person opened, so a wide window can show its page beside the list
  note: null,       // links the last stash skipped, shown on top of the Queue
  from: null,       // the coin Home's arrow grows out of, straight after first run
  go, back, refreshNav, save, say, sound: name => sound(name), wide: () => ctx.cls === 'wide',
};

/* ---- layout classes (docs/UX-GUIDE.md 1) ---- */
let lastW = 0, lastH = 0;
function layout() {
  const W = innerWidth, H = innerHeight;
  // The keyboard never changes the class.
  if (document.activeElement?.matches?.('input,textarea') && W === lastW && H < lastH) return;
  lastW = W; lastH = H;
  const { cls, rail } = layoutOf(W, H);
  const changed = cls !== ctx.cls || rail !== app.classList.contains('rail') || !app.dataset.layout;
  ctx.cls = cls; app.dataset.layout = cls; app.classList.toggle('rail', rail);
  app.classList.toggle('cols', !ctx.wide() && contentWidth(W, rail) >= 680);
  if (!cur) return;
  if (changed && !cur.fixed && screenFor(parse().name) !== curKey) render(true);
  else cur.relayout?.(changed);
}

/* ---- routes ---- */
const SCREENS = { home, queue, vault, settings, job, rules };
const TABBED = new Set(['home', 'queue', 'vault', 'settings']);
let cur = null, curKey = '', curEl = null, nav = null;
function parse() {
  const h = decodeURIComponent(location.hash.replace(/^#\/?/, ''));
  const [name, ...rest] = h.split('/');
  return { name: SCREENS[name] ? name : 'home', arg: rest.join('/') };
}
// On wide screens a download page is the right side of the Queue.
const screenFor = name => name === 'job' && ctx.wide() ? 'queue' : name;
export function go(path, replace) {
  const h = '#/' + path, [to, arg] = path.split('/');
  if (to === 'job') ctx.opened = +arg;
  if (location.hash === h) return render();
  // Tabs replace each other in history, so Back never walks through them.
  if (replace ?? TABBED.has(to)) history.replaceState(null, '', h); else history.pushState(null, '', h);
  render();
}
export function back() { history.back() }

function render(force) {
  if (!ctx.settings || cur?.fixed) return;
  const { name, arg } = parse(), key = screenFor(name), from = curKey;
  if (!force && cur && curKey === key && cur.update) { cur.update(arg); return refreshNav() }
  cur?.unmount?.();
  const el = document.createElement('div'); el.className = 'scr';
  curEl?.remove(); app.prepend(el);
  $$('dialog[open]').forEach(d => d.close()); cur = SCREENS[key]; curKey = key; curEl = el;
  cur.mount(el, arg, ctx, from);
  if (from && from !== 'onb' && from !== key && !force) {
    // Between Home and the Vault the bar is one object that changes shape, so only what is around it fades.
    const one = ctx.cls === 'phone' && [from, key].sort().join() === 'home,vault';
    for (const x of one ? [...el.children].flatMap(c => c.matches('.vfab') ? [] : c.matches('.dock') ? [...c.children].filter(b => !b.matches('.hbar')) : [c]) : [el])
      anim(x, [{ opacity: 0 }, { opacity: 1 }], { duration: 200, easing: 'ease-out' });
  }
  refreshNav();
}

export function refreshNav() {
  // The Download page and Rules are a level down: no nav bar, the back button leads out.
  const at = parse().name; app.classList.toggle('deep', at === 'rules' || (at === 'job' && !ctx.wide()));
  if (!nav) return;
  const { name } = parse(), on = name === 'job' ? 'queue' : name === 'rules' ? 'vault' : name;
  nav.set(on, activeCount(), ctx.settings?.tabBar === 'flush');
}

async function save(o) {
  ctx.settings = await host.setSettings(o);
  apply(); refreshNav();
  return ctx.settings;
}
function apply() { document.documentElement.classList.toggle('less', !!ctx.settings.less) }

/** Said politely to a screen reader, without showing anything. */
function say(text) { const n = $('#say'); if (n) { n.textContent = ''; setTimeout(() => { n.textContent = text }, 50) } }

/* ---- what finished or stopped: one message and one sound ---- */
const seen = new Map();
let news = { done: [], failed: [] }, later = 0, run = 0;
function watch() {
  const t = transitions(seen, store.top());
  const idle = !store.top().some(j => ['queued', 'running', 'downloaded'].includes(j.state) && !j.live);
  if (t.done.length || t.failed.length) {
    news.done.push(...t.done); news.failed.push(...t.failed); run += t.done.length + t.failed.length;
    clearTimeout(later); later = setTimeout(announce, 300);
    if (t.done.length) sound('done');
    if (t.failed.length) sound('fail');
    if (idle && run >= 2) sound('all-done');
  }
  if (idle) run = 0;
}
function announce() {
  const { done, failed } = news; news = { done: [], failed: [] };
  if (done.length) save({ saves: (ctx.settings.saves || 0) + done.length }).catch(() => { });
  const m = messageFor(done, failed, folderName, host.kind === 'web');
  const here = parse(), watching = here.name === 'job' && [...done, ...failed].some(j => j.id === +here.arg);
  if (m && !watching && failed.length) toast(m.title, { sub: m.sub, open: () => go(m.to) });
}

/* ---- Android back: close a sheet, go up a level, else let the system handle it ---- */
window.__stashBack = () => {
  const open = $('dialog[open]'); if (open) { open.close(); return true }
  if (cur?.back?.()) return true;
  const { name, arg } = parse();
  if (name === 'job') { go('queue', true); return true }
  if (name === 'rules') { go('vault', true); return true }
  if (name === 'vault' && arg) { go('vault' + arg.split('/').slice(0, -1).map(p => '/' + p).join(''), true); return true }
  if (name !== 'home' && !cur?.fixed) { go('home', true); return true }
  return false;
};

/* ---- boot ---- */
function splashAway() {
  const s = $('#splash'); if (!s || s.inert) return;
  s.inert = true; // its id stays: the splash's size and colour hang on it
  // The arrow goes first, so it never shows over the one on Home.
  anim(s.firstElementChild, [{ opacity: 1 }, { opacity: 0 }], { duration: 100, fill: 'forwards' });
  anim(s, [{ opacity: 1 }, { opacity: 0 }], { duration: 200, delay: 100, easing: 'ease-out', fill: 'forwards' }).finished.then(() => s.remove());
  if (reduced()) s.remove();
}
function bare(mountIn) {
  app.classList.add('bare');
  const el = document.createElement('div'); el.className = 'scr'; app.appendChild(el);
  mountIn(el); splashAway();
  return el;
}
async function boot() {
  let resize = 0;
  addEventListener('resize', () => { clearTimeout(resize); resize = setTimeout(layout, 60) });
  layout();
  if (host.kind === 'web' && !host.paired()) return showPair();
  try { ctx.info = await host.info() }
  catch (e) {
    if (host.kind !== 'web') console.error(e);
    else return host.paired() ? showAway() : showPair(e.message);
  }
  if (ctx.info?.accent) tint(ctx.info.accent, ctx.info.accentDeep);
  app.classList.toggle('solid', host.kind !== 'android');
  ctx.settings = await host.settings(); apply();
  initSound(() => host.kind !== 'android' && ctx.settings.sounds !== false);
  nav ||= createNav(app, k => go(k), () => click('tick'));
  store.start(host);
  if (!boot.subbed) {
    boot.subbed = true;
    addEventListener('click', e => { if (e.target.closest?.('button,a,[role=button],[role=tab]')) click('tap') }, true);
    store.sub(() => { watch(); refreshNav(); cur?.jobs?.() }); addEventListener('popstate', () => render());
  }
  if (!ctx.settings.onboarded) {
    const el = bare(el => onboarding.mount(el, ctx, async from => {
      await save({ onboarded: true });
      // A new Vault starts with folders for the usual sites; one that already has folders is left alone.
      host.folders().then(t => { if (!t.folders?.length) return host.starterFolders() }).catch(e => toast(e.message));
      // Home mounts underneath first; its arrow starts exactly where the coin's arrow is.
      app.classList.remove('bare'); ctx.from = from; cur = null; curKey = 'onb'; curEl = el; onboarding.unmount();
      history.replaceState(null, '', '#/home'); render(true);
      if (app.classList.contains('rail')) anim(nav.nav, [{ opacity: 0, translate: '-30px 0' }, { opacity: 1, translate: '0 0' }], { duration: 560, delay: 600, easing: EASE_IN, fill: 'backwards' });
    }));
    cur = { fixed: true, back: onboarding.back, relayout: onboarding.relayout }; curKey = 'onb'; curEl = el;
    return;
  }
  render(true); splashAway();
  if (curKey === 'job') cur.update(parse().arg); // its entrance ran under the splash
}
function showPair(msg) {
  const el = bare(el => pair.mount(el, host, msg, () => { el.remove(); app.classList.remove('bare'); boot() }));
}
function showAway() {
  const el = bare(el => {
    el.classList.add('s-away');
    el.innerHTML = '<p>stash is not answering. Check that it is running on your computer.</p><button type="button">Try again</button>';
    $('button', el).onclick = () => { el.remove(); app.classList.remove('bare'); boot() };
  });
}
addEventListener('stash:unpaired', () => {
  if ($('.s-pair')) return;
  store.stop(); host.unpair?.(); $$('.scr', app).forEach(e => e.remove()); cur = null; curEl = null;
  showPair('Pair this browser again: the token changed.');
});
boot().catch(e => { console.error(e); splashAway(); toast(e.message || String(e)) });
