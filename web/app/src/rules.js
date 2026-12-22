// Rules: each rule is a sentence; a press opens the sheet that changes it. The list is in the order the rules win.
import { $, $$, IC, sv, esc, toast, header, sheet } from './util.js';
import { site as siteOf } from './util.js';
import { store } from './store.js';
import { mediaOf } from './job.js';
import { swatch } from './vault.js';

const TYPES = [['', 'anything'], ['video', 'video'], ['audio', 'audio'], ['photo', 'a photo'], ['gif', 'a GIF'], ['playlist', 'a playlist'], ['captions', 'captions']];
const SITES = ['youtube.com', 'instagram.com', 'x.com', 'reddit.com', 'tiktok.com', 'soundcloud.com'];
const typeWord = t => (TYPES.find(x => x[0] === (t || '')) || [t, t])[1];

// What `starterFolders` adds (name, type, site), in the order of the colours it gives them.
const STARTER = [['YouTube', '', 'youtube.com'], ['Music', 'audio', 'youtube.com'], ['Audio', 'audio', ''], ['Instagram', '', 'instagram.com'], ['X', '', 'x.com'], ['TikTok', '', 'tiktok.com'], ['Reddit', '', 'reddit.com']];
const starterFolder = name => folders.find(f => !f.parent && f.name.toLowerCase() === name.toLowerCase());
const TRY = [['video', 'Video'], ['audio', 'Audio'], ['photo', 'Photo']];

let root, ctx, alive = false, rules = [], folders = [], loaded = false, probe = { url: '', type: 'video', out: null }, timer = 0, asked = 0;

export function mount(el, arg, c) {
  root = el; ctx = c; alive = true; loaded = false;
  el.classList.add('s-r');
  el.innerHTML = `<div class="rpg">${header({ title: 'Rules', back: true })}<div class="rbody"></div></div>
<div class="rdock"><div class="rout" hidden><p role="status"></p><div class="seg2" role="group" aria-label="Type of download">${TRY.map(([v, l]) => `<button type="button" data-t="${v}">${l}</button>`).join('')}</div></div>
<div class="rbar"><input type="url" aria-label="Try a link" placeholder="Try a link" autocomplete="off" autocapitalize="off" spellcheck="false"><button type="button" class="add" data-a="new" aria-label="New rule">${sv('<path d="M12 5v14M5 12h14"/>', 2, 21)}</button></div></div>`;
  const i = $('input', el); i.value = probe.url;
  i.oninput = () => { probe.url = i.value.trim(); probe.out = null; drawProbe(); clearTimeout(timer); timer = setTimeout(route, 300) };
  el.onclick = click;
  load();
}
export function unmount() { alive = false; clearTimeout(timer) }

const pathOf = f => { const up = folders.find(x => x.id === f.parent); return up ? pathOf(up) + '/' + f.name : f.name };
const base = () => ctx.info?.folder || 'Downloads/stash';
const sw = (name, colour) => `<i class="sw" style="${swatch(name, colour)}" aria-hidden="true"></i>`;

async function load() {
  try {
    const [r, t] = await Promise.all([ctx.host.rules(), ctx.host.folders()]);
    rules = r.rules || []; folders = t.folders || []; loaded = true;
  } catch (e) { toast(e.message) }
  if (!alive) return;
  draw(); route();
}

const blank = (a, label, value) => `<button type="button" class="bl${value ? '' : ' no'}" data-a="${a}" aria-label="${label}, ${esc(value || 'not chosen')}">${esc(value || '…')}</button>`;
// null: not chosen yet; '': anything, anywhere. `to` is the folder's own name in its sheet.
export const sentence = (type, site, to) => `<p class="sent">If it’s ${blank('type', 'Type', type == null ? '' : typeWord(type))} from ${blank('site', 'Site', site == null ? '' : site || 'anywhere')}, save it to ${to}.</p>`;
/** A finished rule says only what it asks for. */
const words = r => `If it’s ${r.type ? `<b>${esc(typeWord(r.type))}</b>` : ''}${r.type && r.host ? ' ' : ''}${r.host ? `from <b>${esc(r.host)}</b>` : ''}, save it to <b>${esc(r.folder)}</b>`;

function draw() {
  if (!loaded) return;
  const there = STARTER.every(([n]) => starterFolder(n)); // only their rules are missing
  const had = root.contains(document.activeElement) ? document.activeElement.dataset.i : null, box = $('.rbody', root);
  box.innerHTML = rules.length
    ? `<p class="rn">New downloads go by the first rule that fits. Tap one to change it.</p><ol class="rl">${rules.map((r, i) => `<li data-id="${esc(r.id)}"><button type="button" class="rw" data-a="edit" data-i="${i}">${sw(r.folder.split('/').pop(), folders.find(f => f.id === r.id)?.colour)}<span>${words(r)}${r.conflict ? '<small>Another rule says the same. The higher one wins.</small>' : ''}</span><i class="ch" aria-hidden="true">›</i></button></li>`).join('')}<li class="rest" data-id=""><div class="rw"><i class="sw" aria-hidden="true"></i><span>Everything else goes to <b>${esc(base())}</b></span></div></li></ol>`
    : `<p class="rn">Everything lands in ${esc(base())}. Rules sort it into folders for you.</p><section class="r0"><h2>${there ? 'Your folders have no rules' : 'Start with a folder for each'}</h2><div class="fs">${STARTER.map(([n], i) => `<span>${sw(n, `poster-${i % 6}`)}${n}</span>`).join('')}</div><button type="button" class="main" data-a="starter">${there ? 'Add default rules' : 'Add these folders'}</button><button type="button" class="own" data-a="new">Make my own</button></section>`;
  drawProbe();
  if (had != null) $(`[data-i="${had}"]`, root)?.focus();
}
/** The answer to "Try a link" sits above the bar, and the rule that decided it stays lit in the list. */
function drawProbe() {
  if (!loaded) return;
  const o = probe.url ? probe.out : null;
  $('.rout', root).hidden = !o;
  if (o) $('.rout p', root).innerHTML = `Goes to <b>${esc(o.folder || base())}</b>${o.folder || !rules.length ? '' : '. No rule fits.'}`;
  $$('.rout [data-t]', root).forEach(b => b.setAttribute('aria-pressed', b.dataset.t === probe.type));
  $('.rl', root)?.classList.toggle('asked', !!o);
  $$('.rl li', root).forEach(li => li.classList.toggle('hit', !!o && li.dataset.id === (o.folder ? String(o.id) : '')));
}
async function route() {
  if (!/^(https?:\/\/)?[^\s/]+\.[^\s]+$/i.test(probe.url)) return;
  const n = ++asked;
  try { const out = await ctx.host.route(probe.url, probe.type || undefined); if (alive && n === asked) { probe.out = out; drawProbe() } } catch (e) { toast(e.message) }
}

/* ---- the choices behind a blank ---- */
const opt = (v, label, on, off) => `<button type="button" class="opt" data-v="${esc(v)}" aria-pressed="${on}"${off ? ' disabled' : ''}>${esc(label)}${off ? `<small>${off}</small>` : ''}</button>`;
function choose(title, options, field, done) {
  const d = sheet(title, `<h2>${title}</h2><div class="opts">${options}</div>${field ? `<form class="own"><input type="text" aria-label="${field}" placeholder="${field}" autocomplete="off" autocapitalize="off"><button class="main">Use it</button></form>` : ''}`);
  d.onclick = e => { const b = e.target.closest('[data-v]'); if (b) { d.close(); done(b.dataset.v) } };
  const f = $('form', d);
  if (f) f.onsubmit = e => { e.preventDefault(); const v = $('input', f).value.trim(); if (v) { d.close(); done(v, true) } };
}
export const chooseType = (cur, done) => choose('Type', TYPES.map(([v, l]) => opt(v, l, v === cur)).join(''), '', done);
export const chooseSite = (cur, done) => choose('Site', opt('', 'anywhere', cur === '') + [...new Set([...SITES, ...(cur ? [cur] : [])])].map(s => opt(s, s, s === cur)).join(''), 'Another site',
  (v, typed) => done(typed ? v.replace(/^https?:\/\/(www\.)?|\/.*$/gi, '').toLowerCase() : v));
const ruleFor = (type, site) => ({ kind: 'set', ...(site ? { site } : {}), ...(type ? { type } : {}) });
/** Gives a folder the rule, making the folder first when it is new. */
const give = (folder, rule) => folder.id == null ? ctx.host.createFolder({ name: folder.name, rule }) : ctx.host.editFolder(folder.id, { rule });
async function change(work) {
  try { await work() } catch (e) { toast(e.message) }
  if (alive) await load();
}
/** `starterFolders` skips a folder that is there, so one that lost its rule gets it back here first. */
async function addStarter() {
  for (const [n, type, site] of STARTER) { const f = starterFolder(n); if (f) await ctx.host.editFolder(f.id, { rule: ruleFor(type, site) }) }
  if (!STARTER.every(([n]) => starterFolder(n))) await ctx.host.starterFolders();
}
const drop = r => change(async () => {
  await ctx.host.editFolder(r.id, { rule: { kind: 'none' } });
  toast('Rule removed', { sub: 'Tap to undo', icon: IC.undo, open: () => change(() => ctx.host.editFolder(r.id, { rule: ruleFor(r.type, r.host) })) });
});

function click(e) {
  if (e.target.closest('[data-h=back]')) return ctx.go('vault', true);
  const t = e.target.closest('[data-t]')?.dataset.t;
  if (t) { probe.type = t; $$('.rout [data-t]', root).forEach(b => b.setAttribute('aria-pressed', b.dataset.t === t)); return void route() }
  const b = e.target.closest('[data-a]'); if (!b) return;
  if (b.dataset.a === 'new') return ruleSheet();
  if (b.dataset.a === 'edit') return ruleSheet(rules[+b.dataset.i]);
  if (b.dataset.a === 'starter') { b.disabled = true; return void change(addStarter) }
}

/** One sheet makes a rule and changes one: fill the sentence; the dots show what it would have caught. */
function ruleSheet(r) {
  const st = r ? { type: r.type || '', site: r.host || '', folder: { id: r.id, name: r.folder } } : { type: null, site: null, folder: null }; let act = 'type';
  const recent = store.top().filter(j => j.state === 'done').slice(0, 20), title = r ? 'Change rule' : 'New rule';
  const d = sheet(title, '<div class="nr"></div>'), box = $('.nr', d);
  const chip = (v, label, on, off, pre = '') => `<button type="button" class="op" data-v="${esc(v)}" aria-pressed="${on}"${off ? ' disabled' : ''}>${pre}${esc(label)}</button>`;
  const own = label => `<form class="own"><input type="text" aria-label="${label}" placeholder="${label}" autocomplete="off" autocapitalize="off" spellcheck="false"></form>`;
  const paint = () => {
    const asked = !!(st.type || st.site), ok = !!st.folder && asked;
    const hit = recent.map(j => asked && (!st.site || siteOf(j.url) === st.site || siteOf(j.url).endsWith('.' + st.site)) && (!st.type || mediaOf(j) === st.type));
    const tok = (b, label, set) => `<button type="button" class="tok${set ? ' set' : ''}${act === b ? ' act' : ''}" data-b="${b}">${esc(label)}</button>`;
    const options = act === 'type' ? TYPES.map(([v, l]) => chip(v, l, st.type === v)).join('')
      : act === 'site' ? [...new Set(['', ...SITES, st.site || ''])].map(s => chip(s, s || 'anywhere', st.site === s)).join('') + own('Another site')
        // A folder has one rule, so one that already has its own is not offered: nothing is replaced unseen.
        : folders.map(f => chip(f.id, pathOf(f), st.folder?.id === f.id, rules.some(x => x.id === f.id && x.id !== r?.id), sw(f.name, f.colour))).join('') + own('New folder');
    const ask = { type: 'What kind of download?', site: 'From which site?', folder: 'Save it where?' }[act];
    const todo = !asked ? 'Pick a type or a site' : !st.folder ? 'Choose a folder' : r ? 'Save' : 'Add rule';
    box.innerHTML = `<h2>${title}</h2><p class="bs">If it’s ${tok('type', st.type == null ? 'anything' : typeWord(st.type), st.type != null)} from ${tok('site', st.site || 'anywhere', st.site != null)}, save it to ${tok('folder', st.folder?.name || 'a folder', !!st.folder)}.</p><h3>${ask}</h3><div class="ops">${options}</div>`
      + (recent.length ? `<div class="pd" aria-hidden="true">${hit.map(h => `<i class="${h ? 'on' : ''}"></i>`).join('')}</div><small>${asked ? `Would have caught ${hit.filter(Boolean).length} of your last ${recent.length}` : 'Pick a type or a site to see what it would catch'}</small>` : '')
      + `<button type="button" class="main" data-ok${ok ? '' : ' disabled'}>${todo}</button>${r ? '<button type="button" class="del" data-del>Remove rule</button>' : ''}`;
    const f = $('form', box);
    if (f) f.onsubmit = e => {
      e.preventDefault(); const v = $('input', f).value.trim(); if (!v) return;
      if (act === 'site') { st.site = v.replace(/^(https?:\/\/)?(www\.)?|\/.*$/gi, '').toLowerCase(); act = 'folder' } else st.folder = { name: v };
      paint();
    };
  };
  const save = () => change(async () => {
    await give(st.folder, ruleFor(st.type, st.site));
    // The new one first: if that fails, the old rule is still there.
    if (r && st.folder.id !== r.id) await ctx.host.editFolder(r.id, { rule: { kind: 'none' } });
  });
  d.addEventListener('click', e => {
    const b = e.target.closest('button'); if (!b) return;
    if (b.dataset.b) act = b.dataset.b;
    else if (b.dataset.v != null) {
      if (act === 'folder') { const f = folders.find(x => String(x.id) === b.dataset.v); st.folder = { id: f.id, name: pathOf(f) } }
      else { st[act] = b.dataset.v; if (!r) act = act === 'type' && st.site == null ? 'site' : 'folder' }
    } else if ('ok' in b.dataset) { d.close(); return void save() }
    else if ('del' in b.dataset) { d.close(); return void drop(r) }
    paint();
  });
  paint();
}
