// Rules: each rule is a sentence whose blanks open their choices. The list is in the order the rules win.
import { $, $$, IC, esc, toast, header, sheet } from './util.js';
import { shortLink } from './logic.js';
import { site as siteOf } from './util.js';
import { store } from './store.js';
import { mediaOf } from './job.js';

const TYPES = [['', 'anything'], ['video', 'video'], ['audio', 'audio'], ['photo', 'a photo'], ['gif', 'a GIF'], ['playlist', 'a playlist'], ['captions', 'captions']];
const SITES = ['youtube.com', 'instagram.com', 'x.com', 'reddit.com', 'tiktok.com', 'soundcloud.com'];
const typeWord = t => (TYPES.find(x => x[0] === (t || '')) || [t, t])[1];

let root, ctx, alive = false, rules = [], folders = [], loaded = false, probe = { url: '', type: 'video', out: null }, timer = 0, asked = 0;

export function mount(el, arg, c) {
  root = el; ctx = c; alive = true; loaded = false;
  el.classList.add('s-r');
  el.innerHTML = `<div class="rpg">${header({ title: 'Rules', back: true })}<p class="rn">Pick where new downloads go. Tap any highlighted word to change it.</p><button type="button" class="slot" data-a="new"><span class="no">1</span><span class="t">New rule<small>Like: audio from youtube.com goes to Music</small></span><span class="pc">+</span></button><ol class="rl"></ol><p class="dft"></p><p class="rn">When two rules match, the higher one wins.</p>
<section class="try"><h2>Where would this go?</h2><input type="url" aria-label="Link to try" placeholder="Paste a link" autocomplete="off" autocapitalize="off" spellcheck="false"><p class="sent sm"></p><p class="out" role="status"></p></section></div>`;
  const i = $('input', el); i.value = probe.url;
  i.oninput = () => { probe.url = i.value.trim(); probe.out = null; drawProbe(); clearTimeout(timer); timer = setTimeout(route, 300) };
  el.onclick = click;
  load();
}
export function unmount() { alive = false; clearTimeout(timer) }

const pathOf = f => { const up = folders.find(x => x.id === f.parent); return up ? pathOf(up) + '/' + f.name : f.name };
const base = () => ctx.info?.folder || 'Downloads/stash';

async function load() {
  try {
    const [r, t] = await Promise.all([ctx.host.rules(), ctx.host.folders()]);
    rules = r.rules || []; folders = t.folders || []; loaded = true;
  } catch (e) { toast(e.message) }
  if (!alive) return;
  draw(); route();
}

const blank = (a, label, value, i) => `<button type="button" class="bl${value ? '' : ' no'}" data-a="${a}"${i == null ? '' : ` data-i="${i}"`} aria-label="${label}, ${esc(value || 'not chosen')}">${esc(value || '…')}</button>`;
// null: not chosen yet; '': anything, anywhere. `to` is the folder blank, or the folder's own name in its sheet.
export const sentence = (type, site, to, i) => `<p class="sent">If it’s ${blank('type', 'Type', type == null ? '' : typeWord(type), i)} from ${blank('site', 'Site', site == null ? '' : site || 'anywhere', i)}, save it to ${to}.</p>`;

function draw() {
  if (!loaded) return;
  const had = root.contains(document.activeElement) && document.activeElement.dataset.a ? [document.activeElement.dataset.a, document.activeElement.dataset.i] : null;
  $('.rl', root).innerHTML = rules.map((r, i) => `<li data-id="${esc(r.id)}"><span class="no">${i + 2}</span><div>${sentence(r.type || '', r.host || '', blank('folder', 'Folder', r.folder, i), i)}${r.conflict ? '<small>Another rule says the same. The higher one wins.</small>' : ''}</div><button type="button" class="rm" data-a="remove" data-i="${i}" aria-label="Remove the rule for ${esc(r.folder)}">${IC.x}</button></li>`).join('');
  $('.dft', root).textContent = `Everything else goes to ${base()}.`;
  drawProbe();
  if (had) $(`[data-a="${had[0]}"]${had[1] == null ? '' : `[data-i="${had[1]}"]`}`, root)?.focus();
}
function drawProbe() {
  if (!loaded) return;
  const p = $('.try .sent', root), o = probe.out;
  if (!p.contains(document.activeElement)) p.innerHTML = `as ${blank('ptype', 'Type', typeWord(probe.type))}`;
  $('.out', root).textContent = !probe.url || !o ? '' : o.folder ? `${shortLink(probe.url)} goes to ${o.folder}.` : `No rule, so it goes to ${base()}.`;
  $$('.rl li[data-id]', root).forEach(li => li.classList.toggle('hit', !!probe.url && !!o?.folder && li.dataset.id === String(o.id)));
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
// A folder has one rule, so one that already has its own is not offered: nothing is replaced unseen.
const places = (cur, done) => choose('Folder', folders.map(f => { const p = pathOf(f), taken = p !== cur && rules.some(r => r.id === f.id); return opt(f.id, p, p === cur, taken ? 'Has a rule' : '') }).join(''), 'New folder',
  (v, typed) => { const f = !typed && folders.find(x => String(x.id) === v); done(f ? { id: f.id, name: pathOf(f) } : { name: v }) });

const ruleFor = (type, site) => ({ kind: 'set', ...(site ? { site } : {}), ...(type ? { type } : {}) });
/** Gives a folder the rule, making the folder first when it is new. */
const give = (folder, rule) => folder.id == null ? ctx.host.createFolder({ name: folder.name, rule }) : ctx.host.editFolder(folder.id, { rule });
async function change(work) {
  try { await work() } catch (e) { toast(e.message) }
  if (alive) await load();
}
/** One blank of an existing rule changed. */
function edit(r, to) {
  const next = { type: r.type || '', site: r.host || '', folder: { id: r.id, name: r.folder }, ...to };
  if (!next.type && !next.site) return toast('A rule needs a site or a type');
  change(async () => {
    await give(next.folder, ruleFor(next.type, next.site));
    // The new one first: if that fails, the old rule is still there.
    if (next.folder.id !== r.id) await ctx.host.editFolder(r.id, { rule: { kind: 'none' } });
  });
}

function click(e) {
  if (e.target.closest('[data-h=back]')) return ctx.go('vault', true);
  const b = e.target.closest('[data-a]'); if (!b) return;
  const a = b.dataset.a, r = b.dataset.i == null ? null : rules[+b.dataset.i];
  if (a === 'new') return newRule();
  if (a === 'remove') return void change(async () => {
    await ctx.host.editFolder(r.id, { rule: { kind: 'none' } });
    toast('Rule removed', { sub: 'Tap to undo', open: () => change(() => ctx.host.editFolder(r.id, { rule: ruleFor(r.type, r.host) })) });
  });
  if (a === 'ptype') return chooseType(probe.type, v => { probe.type = v; probe.out = null; b.blur(); drawProbe(); $('.try .bl', root).focus(); route() });
  if (a === 'type') return chooseType(r.type || '', v => edit(r, { type: v }));
  if (a === 'site') return chooseSite(r.host || '', v => edit(r, { site: v }));
  if (a === 'folder') return places(r.folder, v => edit(r, { folder: v }));
}

/** A new rule: fill the sentence; the dots show what it would have caught. */
function newRule() {
  const st = { type: null, site: null, folder: null }; let act = 'type';
  const recent = store.top().filter(j => j.state === 'done').slice(0, 20);
  const d = sheet('New rule', '<div class="nr"></div>'), box = $('.nr', d);
  const chip = (v, label, on, off) => `<button type="button" class="op" data-v="${esc(v)}" aria-pressed="${on}"${off ? ' disabled' : ''}>${esc(label)}</button>`;
  const paint = () => {
    const asked = !!(st.type || st.site), ok = !!st.folder && asked;
    const hit = recent.map(j => asked && (!st.site || siteOf(j.url) === st.site || siteOf(j.url).endsWith('.' + st.site)) && (!st.type || mediaOf(j) === st.type));
    const tok = (b, label, set) => `<button type="button" class="tok${set ? ' set' : ''}${act === b ? ' act' : ''}" data-b="${b}">${esc(label)}</button>`;
    const options = act === 'type' ? TYPES.map(([v, l]) => chip(v, l, st.type === v)).join('')
      : act === 'site' ? ['', ...SITES].map(s => chip(s, s || 'anywhere', st.site === s)).join('')
        : folders.map(f => chip(f.id, pathOf(f), st.folder?.id === f.id, rules.some(r => r.id === f.id))).join('') + '<form class="own"><input type="text" aria-label="New folder" placeholder="New folder" autocomplete="off"></form>';
    const ask = { type: 'What kind of download?', site: 'From which site?', folder: 'Save it where?' }[act];
    const todo = !asked ? 'Pick a type or a site' : !st.folder ? 'Choose a folder' : 'Add rule';
    box.innerHTML = `<h2>New rule</h2><p class="bs">If it’s ${tok('type', st.type == null ? 'anything' : typeWord(st.type), st.type != null)} from ${tok('site', st.site || 'anywhere', st.site != null)}, save it to ${tok('folder', st.folder?.name || 'a folder', !!st.folder)}.</p><h3>${ask}</h3><div class="ops">${options}</div>`
      + (recent.length ? `<div class="pd" aria-hidden="true">${hit.map(h => `<i class="${h ? 'on' : ''}"></i>`).join('')}</div><small>${asked ? `Would have caught ${hit.filter(Boolean).length} of your last ${recent.length}` : 'Pick a type or a site to see what it would catch'}</small>` : '')
      + `<button type="button" class="main" data-ok${ok ? '' : ' disabled'}>${todo}</button>`;
    const f = $('form', box);
    if (f) f.onsubmit = e => { e.preventDefault(); const v = $('input', f).value.trim(); if (v) { st.folder = { name: v }; paint() } };
  };
  d.addEventListener('click', e => {
    const b = e.target.closest('button'); if (!b) return;
    if (b.dataset.b) act = b.dataset.b;
    else if (b.dataset.v != null) {
      if (act === 'folder') { const f = folders.find(x => String(x.id) === b.dataset.v); st.folder = { id: f.id, name: pathOf(f) } }
      else { st[act] = b.dataset.v; act = act === 'type' && st.site == null ? 'site' : 'folder' }
    } else if ('ok' in b.dataset) { d.close(); return void change(() => give(st.folder, ruleFor(st.type, st.site))) }
    paint();
  });
  paint();
}
