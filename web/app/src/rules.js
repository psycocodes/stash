// Rules: each rule is a sentence whose blanks open their choices. The list is in the order the rules win.
import { $, $$, IC, esc, toast, header, sheet } from './util.js';
import { shortLink } from './logic.js';

const TYPES = [['', 'anything'], ['video', 'video'], ['audio', 'audio'], ['photo', 'a photo'], ['gif', 'a GIF'], ['playlist', 'a playlist'], ['captions', 'captions']];
const SITES = ['youtube.com', 'instagram.com', 'x.com', 'reddit.com', 'tiktok.com', 'soundcloud.com'];
const typeWord = t => (TYPES.find(x => x[0] === (t || '')) || [t, t])[1];

let root, ctx, alive = false, rules = [], folders = [], loaded = false, draft = null, probe = { url: '', type: 'video', out: null }, timer = 0, asked = 0;

export function mount(el, arg, c) {
  root = el; ctx = c; alive = true; loaded = false;
  el.classList.add('s-r');
  el.innerHTML = `<div class="rpg">${header({ title: 'Rules', back: true })}<p class="rn">When two rules match, the higher one wins. Rules only affect new downloads.</p><ol class="rl"></ol><div class="add"></div>
<section class="try"><h2>Where would this go?</h2><input type="url" aria-label="Link to try" placeholder="Paste a link" autocomplete="off" autocapitalize="off" spellcheck="false"><p class="sent sm"></p><p class="out" role="status"></p></section></div>`;
  const i = $('input', el); i.value = probe.url;
  i.oninput = () => { probe.url = i.value.trim(); probe.out = null; drawProbe(); clearTimeout(timer); timer = setTimeout(route, 300) };
  el.onclick = click;
  load();
}
export function unmount() { alive = false; clearTimeout(timer) }

const pathOf = f => { const up = folders.find(x => x.id === f.parent); return up ? pathOf(up) + '/' + f.name : f.name };
const base = () => ctx.info?.folder || 'Downloads/Stash';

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
  $('.rl', root).innerHTML = rules.length ? rules.map((r, i) => `<li data-id="${esc(r.id)}"><div>${sentence(r.type || '', r.host || '', blank('folder', 'Folder', r.folder, i), i)}${r.conflict ? '<small>Another rule says the same. The higher one wins.</small>' : ''}</div><button type="button" class="rm" data-a="remove" data-i="${i}" aria-label="Remove the rule for ${esc(r.folder)}">${IC.x}</button></li>`).join('') : `<li class="none">No rules yet. Everything goes to ${esc(base())}.</li>`;
  $('.add', root).innerHTML = draft
    ? `${sentence(draft.type, draft.site, blank('folder', 'Folder', draft.folder?.name))}<div class="two"><button type="button" class="pri" data-a="ok"${ready() ? '' : ' disabled'}>Add rule</button><button type="button" data-a="drop">Cancel</button></div>`
    : '<button type="button" class="new" data-a="new">New rule</button>';
  drawProbe();
  if (had) $(`[data-a="${had[0]}"]${had[1] == null ? '' : `[data-i="${had[1]}"]`}`, root)?.focus();
}
const ready = () => !!draft.folder && !!(draft.type || draft.site);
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
  if (a === 'new') { draft = { type: null, site: null, folder: null }; draw(); return $('.add [data-a=type]', root).focus() }
  if (a === 'drop') { draft = null; draw(); return $('.add .new', root).focus() }
  if (a === 'ok') { const d = draft; return void change(async () => { await give(d.folder, ruleFor(d.type, d.site)); draft = null }) }
  if (a === 'remove') return void change(async () => {
    await ctx.host.editFolder(r.id, { rule: { kind: 'none' } });
    toast('Rule removed', { sub: 'Tap to undo', open: () => change(() => ctx.host.editFolder(r.id, { rule: ruleFor(r.type, r.host) })) });
  });
  if (a === 'ptype') return chooseType(probe.type, v => { probe.type = v; probe.out = null; b.blur(); drawProbe(); $('.try .bl', root).focus(); route() });
  if (a === 'type') return chooseType(r ? r.type || '' : draft.type, v => r ? edit(r, { type: v }) : (draft.type = v, draw()));
  if (a === 'site') return chooseSite(r ? r.host || '' : draft.site, v => r ? edit(r, { site: v }) : (draft.site = v, draw()));
  if (a === 'folder') return places(r ? r.folder : draft.folder?.name, v => r ? edit(r, { folder: v }) : (draft.folder = v, draw()));
}
