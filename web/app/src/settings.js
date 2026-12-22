// Settings: grouped cards. Every row works or is not shown: the web page has no notifications, Wi-Fi or
// background rows because `download serve` has nothing behind them.
import { $, $$, sv, esc, size, toast, header, sheet } from './util.js';
import { TIP_URL } from './logic.js';

const IC = {
  dl: sv('<path d="M12 4v11M7 10.5l5 5 5-5M5 19.5h14"/>'), wifi: sv('<path d="M3.5 9.5a12 12 0 0 1 17 0M6.5 12.8a7.5 7.5 0 0 1 11 0M9.5 16a3 3 0 0 1 5 0"/><circle cx="12" cy="19" r=".8"/>'), q: sv('<rect x="3" y="5.5" width="18" height="13" rx="3"/><path d="M10.5 9.5v5l4-2.5z"/>'),
  mu: sv('<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>'), fold: sv('<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>'),
  rule: sv('<path d="M5 7h10M5 12h14M5 17h7"/><circle cx="18" cy="7" r="1.6"/>'), hap: sv('<rect x="7" y="3.5" width="10" height="17" rx="2.5"/><path d="M3.5 9v6M20.5 9v6"/>'), mo: sv('<path d="M4 12h3l2-5 4 10 2-5h5"/>'),
  lock: sv('<rect x="5" y="10.5" width="14" height="10" rx="2.5"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>'), info: sv('<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5M12 8v.2"/>'), eng: sv('<rect x="5" y="5" width="14" height="14" rx="3"/><path d="M9 2.5v2.5M15 2.5v2.5M9 19v2.5M15 19v2.5M2.5 9h2.5M2.5 15h2.5M19 9h2.5M19 15h2.5"/>'),
  bell: sv('<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15zM10 20a2 2 0 0 0 4 0"/>'), bat: sv('<rect x="3" y="7.5" width="16" height="9" rx="2.5"/><path d="M21 10.5v3M6.5 10.5v3M9.5 10.5v3"/>'), disk: sv('<ellipse cx="12" cy="6.5" rx="7.5" ry="3"/><path d="M4.5 6.5v11c0 1.7 3.4 3 7.5 3s7.5-1.3 7.5-3v-11M4.5 12c0 1.7 3.4 3 7.5 3s7.5-1.3 7.5-3"/>'),
  bar: sv('<rect x="3.5" y="14.5" width="17" height="5" rx="2.5"/><path d="M7.5 17h1M11.5 17h1M15.5 17h1"/>'), err: sv('<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5v5.5M12 16v.2"/>'), ok: sv('<circle cx="12" cy="12" r="8.5"/><path d="M8.5 12.2l2.3 2.3 4.7-4.8"/>'), snd: sv('<path d="M5 9.5h3l4-3.5v12l-4-3.5H5z"/><path d="M15.5 9a4 4 0 0 1 0 6"/>'), doc: sv('<path d="M7 3.5h7l4 4v13H7z"/><path d="M14 3.5v4h4M9.5 12h6M9.5 15.5h6"/>'),
};
const QUAL = [[null, 'Best', 'Best, no limit'], [2160, '2160p', 'Best, up to 2160p'], [1440, '1440p', 'Best, up to 1440p'], [1080, '1080p', 'Best, up to 1080p'], [720, '720p', 'Best, up to 720p'], [480, '480p', 'Best, up to 480p']];
const AUD = [[true, 'M4A', 'AAC in M4A, plays everywhere'], [false, 'Original', 'The best the site has, as it comes']];
const AT_ONCE_MAX = 8; // the Android app's own limit (AppSettings.kt)
const COFFEE_AT = 50;
const DEFAULTS = { atOnce: 3, tabBar: 'island', nprog: true, ndone: true, nfail: true, sounds: true, haptics: true, less: false };
const FONTS = [['Geist and Geist Mono', 'The Geist Project Authors'], ['Bricolage Grotesque', 'The Bricolage Grotesque Project Authors']];
let root, ctx, S, prefs = {}, rules = null, used = null;

export function mount(el, arg, c) {
  root = el; ctx = c; S = { ...DEFAULTS, ...c.settings }; rules = null; used = null;
  el.classList.add('s-set');
  draw();
  c.host.prefs().then(p => { prefs = p || {}; draw() }).catch(() => { });
  c.host.rules().then(r => { rules = (r.rules || []).length; draw() }).catch(() => { });
  c.host.vault('').then(v => { used = v.files.reduce((s, f) => s + f.size, 0) + v.folders.reduce((s, f) => s + f.size, 0); draw() }).catch(() => { });
}

const sw = (k, label) => `<button type="button" class="tgl${S[k] ? ' on' : ''}" data-t="${k}" role="switch" aria-checked="${!!S[k]}" aria-label="${label}"><i></i></button>`;
const chev = '<em class="ch" aria-hidden="true">›</em>';
const onceCtl = () => `<span class="stp"><button type="button" data-n="-1" aria-label="Fewer"${S.atOnce <= 1 ? ' disabled' : ''}>−</button><span aria-live="polite">${S.atOnce}</span><button type="button" data-n="1" aria-label="More"${S.atOnce >= AT_ONCE_MAX ? ' disabled' : ''}>+</button></span>`;
const toggle = (icon, k, title, sub) => [icon, title, sub, sw(k, title)];
function groups() {
  const android = ctx.host.kind === 'android', system = android && !!ctx.host.openSystem;
  const q = QUAL.find(x => x[0] == (prefs.max_height ?? null)) || [prefs.max_height, prefs.max_height + 'p', `Best, up to ${prefs.max_height}p`];
  const a = AUD.find(x => x[0] === !!prefs.compat), folder = esc(ctx.info?.folder || 'Downloads/Stash'), where = android ? 'on this phone' : 'on your computer';
  return [['DOWNLOADS', [android && [IC.dl, 'At once', 'How many download at the same time', onceCtl(), 'once'],
    android && toggle(IC.wifi, 'wifiOnly', 'Wi-Fi only', 'Wait for Wi-Fi before starting'),
    [IC.q, 'Video quality', q[2], chev, 'qual'], [IC.mu, 'Audio only saves as', a[0] ? 'M4A' : 'Original format', chev, 'aud'],
    android && toggle(IC.dl, 'background', 'Keep going in the background', 'Downloads continue when you leave stash'),
    system && [IC.bat, 'Battery', 'Android’s battery setting for stash', chev, 'battery']]],
  ['SAVING', [[IC.fold, 'Base folder', `${folder} · ${android ? 'on this phone' : where}`, chev, 'base'],
    [IC.rule, 'Folder rules', rules == null ? 'Where each site goes' : `${rules} rule${rules == 1 ? '' : 's'} · where each site goes`, chev, 'rules']]],
  ['NOTIFICATIONS', android ? [toggle(IC.dl, 'nprog', 'Progress', 'A quiet notification while downloads run' + (S.background ? ' · needed in the background' : '')),
    toggle(IC.ok, 'ndone', 'When a download finishes', 'Tap it to open the file'), toggle(IC.err, 'nfail', 'When something fails', 'With Retry right in the notification'),
    system && [IC.bell, 'Android notification settings', 'Channels, lock screen, dots', chev, 'notifications']] : []],
  ['LOOK & FEEL', [[IC.bar, 'Tab bar', S.tabBar == 'flush' ? 'Edge to edge' : 'Floats over pages', `<span class="seg pl" role="radiogroup" aria-label="Tab bar">${[['island', 'Floating'], ['flush', 'Flush']].map(([v, l]) => `<button type="button" data-isl="${v}" class="${S.tabBar == v ? 'on' : ''}" role="radio" aria-checked="${S.tabBar == v}">${l}</button>`).join('')}</span>`],
    toggle(IC.snd, 'sounds', 'Sounds', 'Short sounds when something is stashed, saved or stuck'),
    android && toggle(IC.hap, 'haptics', 'Haptics', 'A small tick when a download finishes'), toggle(IC.mo, 'less', 'Less motion', 'Fades instead of slides')]],
  ['PRIVACY', [[IC.lock, `Everything stays ${where}`, 'No account, nothing sent anywhere but the site', '']]],
  ['STORAGE', [[IC.disk, 'Space used', used == null ? '…' : `${size(used)} in ${folder}`, '']]],
  ['ABOUT', [[IC.info, 'Version', esc(ctx.info?.version || '—'), ''], [IC.eng, 'Engine', android ? 'Runs on this phone' : 'Runs on your computer, in download serve', ''], [IC.doc, 'Licenses', 'Fonts under the SIL Open Font License', chev, 'licenses']]]]
    .map(([g, rows]) => [g, rows.filter(Boolean)]).filter(([, rows]) => rows.length);
}
function rowH([ic, t, sub, right, k]) { return `<div class="sr"${k && k != 'once' ? ` data-r="${k}" role="button" tabindex="0"` : ''}><span class="si">${ic}</span><div><b>${t}</b><small>${sub}</small></div>${right}</div>${k == 'once' && S.atOnce > 5 ? '<p class="wn">More than 5 at once can make your phone warm and slow, and some sites slow you down.</p>' : ''}` }
/** Asked once, at 50 saves, and only when there is a link to give. */
const coffee = () => TIP_URL && (S.saves || 0) >= COFFEE_AT && !S.coffeeNo
  ? `<div class="grp coffee"><p><b>Buy me a coffee</b><small>stash is free. Tips keep it going.</small></p><a href="${esc(TIP_URL)}" target="_blank" rel="noopener">Buy me a coffee</a><button type="button" data-no>Not now</button></div>` : '';
function draw() {
  const v = $('.view', root), y = v ? v.scrollTop : 0;
  const had = root.contains(document.activeElement) ? document.activeElement : null;
  const key = had && ['data-t', 'data-r', 'data-n', 'data-isl'].map(a => had.hasAttribute(a) && `[${a}="${had.getAttribute(a)}"]`).find(Boolean);
  root.innerHTML = `<div class="view">${header({ title: 'Settings' })}${coffee()}${groups().map(([g, rows]) => `<div class="grp"><small class="gl">${g}</small><div class="gb">${rows.map(rowH).join('')}</div></div>`).join('')}</div>`;
  $('.view', root).scrollTop = y;
  bind();
  if (key) $(key, root)?.focus({ preventScroll: true });
}
async function save(o) {
  try { await ctx.save(o); S = { ...S, ...ctx.settings } } catch (e) { toast(e.message) }
  draw();
}
function bind() {
  const act = (e, fn) => { e.onclick = fn; if (e.tagName !== 'BUTTON') e.onkeydown = ev => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); fn(ev) } } };
  $$('[data-isl]', root).forEach(e => act(e, () => save({ tabBar: e.dataset.isl })));
  $$('[data-t]', root).forEach(e => act(e, () => save({ [e.dataset.t]: !S[e.dataset.t] })));
  $$('[data-n]', root).forEach(e => act(e, () => save({ atOnce: Math.max(1, Math.min(AT_ONCE_MAX, (S.atOnce || 3) + +e.dataset.n)) })));
  const no = $('[data-no]', root); if (no) act(no, () => save({ coffeeNo: true }));
  $$('[data-r]', root).forEach(e => act(e, async () => {
    const k = e.dataset.r;
    if (k == 'qual') pick('Video quality', 'The most stash saves. A smaller limit means smaller files.', QUAL.map(([v, l, s]) => [l, s, (prefs.max_height ?? null) === v, () => setP({ max_height: v })]));
    else if (k == 'aud') pick('Audio only saves as', 'For links you save as audio only.', AUD.map(([v, l, s]) => [l, s, !!prefs.compat === v, () => setP({ compat: v })]));
    else if (k == 'base') baseSheet();
    else if (k == 'rules') ctx.go('rules');
    else if (k == 'licenses') sheet('Licenses', `<h2>Licenses</h2><p>SIL Open Font License 1.1.</p>${FONTS.map(([f, by]) => `<p>${f}. ${by}.</p>`).join('')}`);
    else try { await ctx.host.openSystem(k) } catch (err) { toast(err.message) }
  }));
}
async function setP(o) { try { prefs = await ctx.host.setPrefs(o); draw() } catch (e) { toast(e.message) } }

const option = (title, sub, on, i) => `<button type="button" class="opt" data-i="${i}" aria-pressed="${on}"><span>${title}<small>${sub}</small></span>${on ? '<em aria-hidden="true">✓</em>' : ''}</button>`;
function pick(title, note, opts) {
  const d = sheet(title, `<h2>${title}</h2><p>${note}</p><div class="opts">${opts.map(([l, s, on], i) => option(l, s, on, i)).join('')}</div>`);
  $$('[data-i]', d).forEach(e => e.onclick = () => { d.close(); opts[+e.dataset.i][3]() });
}
function baseSheet() {
  const android = ctx.host.kind === 'android', folder = esc(ctx.info?.folder || 'Downloads/Stash');
  const d = sheet('Base folder', `<h2>Base folder</h2><p>Everything stash saves goes in here. Folder rules sort it into folders inside.</p>
 <div class="opts"><div class="opt" aria-pressed="true"><span>${folder}<small>${android ? 'On this phone' : 'On your computer · set with download serve --out'}</small></span><em aria-hidden="true">✓</em></div></div>
 ${android ? '<button type="button" class="main" data-c>Choose another folder</button>' : ''}<p class="fine">Changing it only affects new downloads. What you already have stays where it is.</p>`);
  const c = $('[data-c]', d);
  if (c) c.onclick = async () => { try { const r = await ctx.host.chooseFolder(); if (r && r.label) { ctx.info = { ...ctx.info, folder: r.label }; d.close(); draw() } } catch (e) { toast(e.message) } };
}
