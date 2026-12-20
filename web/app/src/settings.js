// Settings: the artifact's "Settings decided" (round 3): grouped cards, the stepper, the tab bar pill toggle.
import { $, $$, sv, esc, size, toast, anim, EASE_IN, EASE_OUT } from './util.js';

const IC = {
  dl: sv('<path d="M12 4v11M7 10.5l5 5 5-5M5 19.5h14"/>'), wifi: sv('<path d="M3.5 9.5a12 12 0 0 1 17 0M6.5 12.8a7.5 7.5 0 0 1 11 0M9.5 16a3 3 0 0 1 5 0"/><circle cx="12" cy="19" r=".8"/>'), q: sv('<rect x="3" y="5.5" width="18" height="13" rx="3"/><path d="M10.5 9.5v5l4-2.5z"/>'),
  mu: sv('<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>'), fold: sv('<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>'), clock: sv('<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>'),
  rule: sv('<path d="M5 7h10M5 12h14M5 17h7"/><circle cx="18" cy="7" r="1.6"/>'), hap: sv('<rect x="7" y="3.5" width="10" height="17" rx="2.5"/><path d="M3.5 9v6M20.5 9v6"/>'), mo: sv('<path d="M4 12h3l2-5 4 10 2-5h5"/>'),
  lock: sv('<rect x="5" y="10.5" width="14" height="10" rx="2.5"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>'), info: sv('<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5M12 8v.2"/>'), eng: sv('<rect x="5" y="5" width="14" height="14" rx="3"/><path d="M9 2.5v2.5M15 2.5v2.5M9 19v2.5M15 19v2.5M2.5 9h2.5M2.5 15h2.5M19 9h2.5M19 15h2.5"/>'),
  bell: sv('<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15zM10 20a2 2 0 0 0 4 0"/>'), bat: sv('<rect x="3" y="7.5" width="16" height="9" rx="2.5"/><path d="M21 10.5v3M6.5 10.5v3M9.5 10.5v3"/>'), disk: sv('<ellipse cx="12" cy="6.5" rx="7.5" ry="3"/><path d="M4.5 6.5v11c0 1.7 3.4 3 7.5 3s7.5-1.3 7.5-3v-11M4.5 12c0 1.7 3.4 3 7.5 3s7.5-1.3 7.5-3"/>'),
  bar: sv('<rect x="3.5" y="14.5" width="17" height="5" rx="2.5"/><path d="M7.5 17h1M11.5 17h1M15.5 17h1"/>'), err: sv('<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5v5.5M12 16v.2"/>'), ok: sv('<circle cx="12" cy="12" r="8.5"/><path d="M8.5 12.2l2.3 2.3 4.7-4.8"/>'), snd: sv('<path d="M5 9.5h3l4-3.5v12l-4-3.5H5z"/><path d="M15.5 9a4 4 0 0 1 0 6"/>'), doc: sv('<path d="M7 3.5h7l4 4v13H7z"/><path d="M14 3.5v4h4M9.5 12h6M9.5 15.5h6"/>'),
};
const QUAL = [[null, 'Best', 'Best, no limit'], [2160, '2160p', 'Best, up to 2160p'], [1440, '1440p', 'Best, up to 1440p'], [1080, '1080p', 'Best, up to 1080p'], [720, '720p', 'Best, up to 720p'], [480, '480p', 'Best, up to 480p']];
const AUD = [[true, 'M4A', 'AAC in M4A, plays everywhere'], [false, 'Original', 'The best the site has, as it comes']];
let root, ctx, S, prefs = {}, rules = 0, used = null, sheetOpen = null;

export function mount(el, arg, c) {
  root = el; ctx = c; S = { nprog: true, ndone: true, nfail: true, nsnd: false, hap: true, mo: false, ...c.settings };
  el.classList.add('s-set');
  draw();
  c.host.prefs().then(p => { prefs = p || {}; draw() }).catch(() => {});
  c.host.folders().then(t => { rules = (t.folders || []).filter(f => f.rule).length; draw() }).catch(() => {});
  c.host.vault('').then(v => { used = v.files.reduce((s, f) => s + f.size, 0) + v.folders.reduce((s, f) => s + f.size, 0); draw() }).catch(() => {});
}
export function back() { if (sheetOpen) { sheetOpen(); return true } return false }

const sw = k => `<span class="tgl${S[k] ? ' on' : ''}" data-t="${k}" role="switch" aria-checked="${!!S[k]}" tabindex="0"><i></i></span>`;
const chev = '<em class="ch">›</em>';
function onceCtl() { const v = S.atOnce > 10 ? '∞' : S.atOnce; return `<span class="stp"><b data-n="-1" role="button" aria-label="Fewer">−</b><span aria-live="polite">${v}</span><b data-n="1" role="button" aria-label="More">+</b></span>` }
function onceBlock() {
  const w = S.atOnce > 10 ? 'No limit: every download starts at once. Your phone may get warm and slow, and some sites may slow you down or block you for a while.' : S.atOnce > 5 ? 'More than 5 at once can make your phone warm and slow, and some sites slow you down.' : '';
  return w ? `<p class="wn">${w}</p>` : '';
}
function groups() {
  const android = ctx.host.kind === 'android', q = QUAL.find(x => x[0] == (prefs.max_height ?? null)) || [prefs.max_height, prefs.max_height + 'p', `Best, up to ${prefs.max_height}p`];
  const a = AUD.find(x => x[0] === !!prefs.compat), folder = ctx.info?.folder || 'Downloads/Stash', where = android ? 'on this phone' : 'on your computer';
  return [['DOWNLOADS', [[IC.dl, 'At once', 'How many download at the same time', onceCtl(), 'once'],
    android && [IC.wifi, 'Wi-Fi only', 'Wait for Wi-Fi before starting', sw('wifiOnly')],
    [IC.q, 'Video quality', q[2], chev, 'qual'], [IC.mu, 'Audio only saves as', a[0] ? 'M4A' : 'Original format', chev, 'aud'],
    android && [IC.dl, 'Keep going in the background', 'Downloads continue when you leave stash', sw('background')],
    android && [IC.bat, 'Battery', 'Not restricted · recommended', chev, 'bat']]],
  ['SAVING', [[IC.fold, 'Base folder', `${esc(folder)} · ${android ? 'default' : where}`, chev, 'base'],
    [IC.rule, 'Folder rules', `${rules} rule${rules == 1 ? '' : 's'} · where each site goes`, chev, 'rules'],
    [IC.clock, 'Finished rows in the Queue', 'Stay until you clear them · the files are never touched', '']]],
  ['NOTIFICATIONS', [[IC.dl, 'Progress', 'A quiet notification while downloads run' + (S.background && android ? ' · needed in the background' : ''), sw('nprog')], [IC.ok, 'When a download finishes', 'Tap it to open the file', sw('ndone')],
    [IC.err, 'When something fails', 'With Retry right in the notification', sw('nfail')], [IC.snd, 'Sound', 'Off means silent, just the icon', sw('nsnd')],
    android && [IC.bell, 'Android notification settings', 'Channels, lock screen, dots', chev, 'nset']]],
  ['LOOK & FEEL', [[IC.bar, 'Tab bar', S.tabBar == 'flush' ? 'Edge to edge' : 'Floats over pages', `<span class="seg pl" role="radiogroup" aria-label="Tab bar">${[['island', 'Floating'], ['flush', 'Flush']].map(([v, l]) => `<b data-isl="${v}" class="${S.tabBar == v ? 'on' : ''}" role="radio" aria-checked="${S.tabBar == v}" tabindex="0">${l}</b>`).join('')}</span>`],
    android && [IC.hap, 'Haptics', 'A small tick when a download finishes', sw('hap')], [IC.mo, 'Less motion', 'Fades instead of slides', sw('mo')]]],
  ['PRIVACY', [[IC.lock, `Everything stays ${where}`, 'No account, nothing sent anywhere but the site', '']]],
  ['STORAGE', [[IC.disk, 'Space used', used == null ? '…' : `${size(used)} in ${esc(folder)}`, '']]],
  ['ABOUT', [[IC.info, 'Version', esc(ctx.info?.version || '—'), ''], [IC.eng, 'Engine', android ? 'Runs on this phone' : 'Runs on your computer, in download serve', ''], [IC.doc, 'Licenses', 'Geist and Geist Mono, SIL Open Font License', '']]]]
    .map(([g, rows]) => [g, rows.filter(Boolean)]);
}
function rowH([ic, t, sub, right, k]) { return `<div class="sr"${k && k != 'once' ? ` data-r="${k}" role="button" tabindex="0"` : ''}><span class="si">${ic}</span><div><b>${t}</b><small>${sub}</small></div>${right}</div>${k == 'once' ? `<div class="ob">${onceBlock()}</div>` : ''}` }
function draw() {
  const v = $('.view', root), y = v ? v.scrollTop : 0;
  root.innerHTML = `<div class="view sv look-cards"><div class="hdr"><div><h4>Settings</h4></div></div>${groups().map(([g, rows]) => `<div class="grp"><small class="gl">${g}</small><div class="gb">${rows.map(rowH).join('')}</div></div>`).join('')}</div>`;
  $('.view', root).scrollTop = y;
  bind();
}
async function save(o) { Object.assign(S, o); ctx.settings = await ctx.host.setSettings(o); draw(); ctx.refreshNav() }
function bind() {
  const act = (e, fn) => { e.onclick = fn; e.onkeydown = ev => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); fn(ev) } } };
  $$('[data-isl]', root).forEach(e => act(e, () => save({ tabBar: e.dataset.isl })));
  $$('[data-t]', root).forEach(e => act(e, ev => { ev.stopPropagation(); save({ [e.dataset.t]: !S[e.dataset.t] }) }));
  $$('[data-n]', root).forEach(e => act(e, ev => { ev.stopPropagation(); save({ atOnce: Math.max(1, Math.min(11, (S.atOnce || 3) + +e.dataset.n)) }) }));
  $$('[data-r]', root).forEach(e => act(e, () => {
    const k = e.dataset.r;
    if (k == 'qual') pick('Video quality', 'The most stash saves. A smaller limit means smaller files.', QUAL.map(([v, l, s]) => [l, s, (prefs.max_height ?? null) === v, () => setP({ max_height: v })]));
    else if (k == 'aud') pick('Audio only saves as', 'For links you save as audio only.', AUD.map(([v, l, s]) => [l, s, !!prefs.compat === v, () => setP({ compat: v })]));
    else if (k == 'base') baseSheet();
    else if (k == 'rules') ctx.go('vault');
  }));
}
async function setP(o) { try { prefs = await ctx.host.setPrefs(o); draw() } catch (e) { toast(e.message) } }

function sheet(html) {
  const sc = document.createElement('div'); sc.className = 'scrim'; const sh = document.createElement('div'); sh.className = 'sheet'; sh.setAttribute('role', 'dialog'); sh.innerHTML = html;
  root.append(sc, sh);
  anim(sc, [{ opacity: 0 }, { opacity: 1 }], { duration: 220 }); anim(sh, [{ transform: 'translateY(100%)' }, { transform: 'none' }], { duration: 380, easing: EASE_IN });
  const close = sheetOpen = () => { sheetOpen = null; anim(sc, [{ opacity: 1 }, { opacity: 0 }], { duration: 200, fill: 'forwards' }); anim(sh, [{ transform: 'none' }, { transform: 'translateY(100%)' }], { duration: 260, easing: EASE_OUT, fill: 'forwards' }).finished.then(() => { sc.remove(); sh.remove() }) };
  sc.onclick = close;
  return { sh, close };
}
function pick(title, note, opts) {
  const { sh, close } = sheet(`<div style="padding:4px 6px 0"><b style="font-size:17px">${title}</b><p style="font-size:12.5px;color:var(--t3);margin:4px 0 14px">${note}</p>
  ${opts.map(([l, s, on], i) => `<div class="sr" data-i="${i}" role="button" tabindex="0" style="${on ? 'background:#222;border-radius:16px' : ''}"><div><b>${l}</b><small>${s}</small></div><em class="ch">${on ? '✓' : ''}</em></div>`).join('')}</div>`);
  $$('[data-i]', sh).forEach(e => e.onclick = () => { opts[+e.dataset.i][3](); close() });
}
async function baseSheet() {
  const android = ctx.host.kind === 'android', folder = esc(ctx.info?.folder || 'Downloads/Stash');
  const { sh, close } = sheet(`<div style="padding:4px 6px 0"><b style="font-size:17px">Base folder</b><p style="font-size:12.5px;color:var(--t3);margin:4px 0 14px">Everything stash saves goes in here. Folder rules sort it into folders inside.</p>
 <div class="sr" style="background:#222;border-radius:16px"><span class="si">${IC.fold}</span><div><b>${folder}</b><small>${android ? 'Default · on this phone' : 'On your computer · set with download serve --out'}</small></div><em class="ch">✓</em></div>
 ${android ? `<div class="sr" data-c role="button" tabindex="0"><span class="si">${IC.fold}</span><div><b>Choose another folder…</b><small>Opens Android's folder picker</small></div><em class="ch">›</em></div>` : ''}
 <p style="font-size:11.5px;color:var(--t3);margin:10px 4px 0">Changing it only affects new downloads. What you already have stays where it is.</p></div>`);
  const c = $('[data-c]', sh);
  if (c) c.onclick = async () => { try { const r = await ctx.host.chooseFolder(); if (r && r.label) { ctx.info = { ...ctx.info, folder: r.label }; close(); draw() } } catch (e) { toast(e.message) } };
}
