// Development only, outside the shipped bundle: a window.stashHost that follows the shared data contract
// (docs/BUILD-REQUIREMENTS.md). Load it before src/main.js, for example with Playwright's addInitScript.
// Options: window.__fake = { kind: 'web' | 'android', onboarded, scene: 'full' | 'empty', clipboard, tick }
(() => {
  const o = { kind: 'android', onboarded: true, scene: 'full', clipboard: '', tick: true, ...window.__fake };
  const now = () => Math.floor(Date.now() / 1000);
  const art = (a, b) => 'data:image/svg+xml,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="320" height="180"><defs><linearGradient id="g" x2="1" y2="1"><stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient></defs><rect width="320" height="180" fill="url(#g)"/><circle cx="230" cy="60" r="38" fill="#fff" opacity=".35"/></svg>`);
  let rev = 1, next = 100;
  const job = (id, state, title, site, more = {}) => ({ id, kind: 'video', state, url: `https://www.${site}/watch?v=${id}abc`, title, site, progress: state === 'done' ? 1 : 0, bytes: 0, live: false, files: [], paths: [], options: {}, parent: null, index: 0, created: now() - 120, updated: now() - 60, folder: 'YouTube', attempts: 0, ...more });
  const long = 'A very long title that keeps going so wrapping and cutting off can be checked on a narrow screen';
  const jobs = o.scene === 'empty' ? [] : [
    job(1, 'running', 'Coast road at night, full drive', 'youtube.com', { progress: .42, bytes: 180e6, total: 430e6, stage: 'video', thumbnail: true, options: { max_height: 1080 } }),
    job(2, 'running', long, 'instagram.com', { progress: .18, bytes: 4e6, total: 22e6, stage: 'audio', folder: 'Reels' }),
    job(3, 'queued', 'Kitchen song <img src=x onerror=alert(1)>', 'youtube.com', { folder: 'Music', options: { mode: 'audio' } }),
    job(4, 'paused', 'Mountain timelapse', 'reddit.com', { progress: .63, bytes: 61e6, total: 96e6, folder: null }),
    job(5, 'failed', 'A private video', 'youtube.com', { progress: .2, error: 'Sign in to confirm your age', error_code: 'sign_in', attempts: 3 }),
    job(6, 'failed', 'Gone post', 'x.com', { error: 'HTTP 404', error_code: 'removed', attempts: 1 }),
    job(7, 'done', 'Harbour in the morning', 'youtube.com', { thumbnail: true, paths: ['YouTube/harbour.mp4'], bytes: 0, missing_subtitles: ['en'] }),
    job(8, 'done', 'Rain on a tin roof', 'soundcloud.com', { paths: ['Music/rain.mp3'], folder: 'Music' }),
    job(9, 'running', 'Cooking basics', 'youtube.com', { kind: 'playlist', progress: .3, items: { total: 12, saved: 3, failed: 2 } }),
    ...Array.from({ length: 12 }, (_, i) => job(20 + i, i < 3 ? 'done' : i < 5 ? 'failed' : i < 8 ? 'running' : 'queued', `Lesson ${i + 1}, knife work`, 'youtube.com', { parent: 9, index: i, progress: i < 3 ? 1 : i < 8 ? .2 + i / 12 : 0, ...(i > 2 && i < 5 ? { error: 'private', error_code: 'refused' } : {}) })),
    job(10, 'running', 'Harbour camera, live', 'youtube.com', { live: true, bytes: 310e6, secs: 754 }),
  ];
  const files = { '': [], YouTube: [['harbour.mp4', 48e6]], Music: [['rain.mp3', 7e6], ['A long song name that will not fit on one line of a tile.m4a', 9e6]], Reels: [['dance.mp4', 12e6], ['cat.gif', 2e6], ['sunset.jpg', 1e6]] };
  let tree = [
    { id: 1, parent: null, name: 'YouTube', order: 0, rule: { host: 'youtube.com', origin: 'inferred' } },
    { id: 2, parent: null, name: 'Music', order: 1, rule: { type: 'audio', origin: 'explicit' } },
    { id: 3, parent: null, name: 'Reels', order: 2, rule: { host: 'instagram.com', type: 'video', origin: 'explicit' } },
    { id: 4, parent: null, name: 'Wallpapers', order: 3 },
  ];
  if (o.scene === 'empty') { tree = []; for (const k in files) delete files[k] }
  let removed = null;
  const touch = j => { j.updated = now(); rev++ };
  const gone = [];
  const site = u => { try { return new URL(u).hostname.replace(/^www\./, '') } catch { return '' } };
  const linksIn = text => [...String(text).matchAll(/https?:\/\/[^\s<>"]+/g)].map(m => ({ url: m[0], site: site(m[0]) }));
  const folder = name => tree.find(f => f.name === name);
  const vault = path => {
    const kids = path ? [] : tree;
    return { path, folders: kids.map(f => ({ id: f.id, name: f.name, path: f.name, items: (files[f.name] || []).length, size: (files[f.name] || []).reduce((a, x) => a + x[1], 0), rule: f.rule })), files: (files[path] || []).map(([name, size], i) => { const ext = name.split('.').pop(); return { name, size, path: (path ? path + '/' : '') + name, ext, type: /m4a|mp3/.test(ext) ? 'audio' : ext === 'gif' ? 'gif' : ext === 'jpg' ? 'photo' : 'video', modified: now() - i * 3600 } }) };
  };
  const snapshot = () => structuredClone({ next_id: 9, folders: tree });
  const route = (url, type) => {
    const s = site(/^https?:/.test(url) ? url : 'https://' + url);
    const f = tree.find(f => f.rule && (!f.rule.host || f.rule.host === s) && (!f.rule.type || f.rule.type === type));
    return { folder: f?.name ?? null, id: f?.id ?? null, rule: f?.rule ?? null };
  };
  let settings = { atOnce: 3, wifiOnly: false, background: true, tabBar: 'island', onboarded: o.onboarded, saves: 3 };
  try { settings = { ...settings, ...JSON.parse(sessionStorage.getItem('fake.settings') || '{}') } } catch { }
  let prefs = { compat: false, max_height: null, subtitles: true };
  const perms = { notifications: 'ask', storage: 'granted' };
  const wait = ms => new Promise(r => setTimeout(r, ms));

  if (o.tick) setInterval(() => {
    for (const j of jobs) if (j.state === 'running' && !j.parent) {
      if (j.live) { j.bytes += 8e5; j.secs++ }
      else { j.progress = Math.min(.97, j.progress + .002); j.bytes = Math.round((j.total || 2e8) * j.progress) }
      touch(j);
    }
  }, 500);

  window.__jobs = jobs;
  window.__touch = id => touch(jobs.find(j => j.id === id));
  const host = window.stashHost = {
    kind: o.kind,
    paired: () => true,
    info: async () => ({ app: 'stash', version: 'dev', folder: 'Downloads/Stash' }),
    changes: async (since, ms) => { if (since >= rev) await wait(Math.min(ms, o.kind === 'android' ? 0 : 400)); return { full: !since, rev, jobs: structuredClone(jobs), removed: [...gone] } },
    async submit({ url, text, mode, playlist }) {
      const found = linksIn(text || url), skipped = [], made = [];
      for (const l of found) {
        if (l.site.endsWith('.invalid')) { skipped.push({ url: l.url, reason: 'unsupported' }); continue }
        const j = job(++next, 'queued', '', l.site, { url: l.url, options: mode ? { mode } : {}, kind: playlist ? 'playlist' : 'video' }); jobs.push(j); touch(j); made.push(j);
      }
      if (!made.length) throw new Error('stash does not support this link');
      return structuredClone({ job: made[0], jobs: made, skipped });
    },
    async control(id, action) {
      const i = jobs.findIndex(j => j.id === +id); if (i < 0) throw new Error('No such download');
      const j = jobs[i];
      if (action === 'remove') { jobs.splice(i, 1); gone.push(j.id); rev++; return { removed: j.id } }
      j.state = { pause: 'paused', resume: 'running', retry: 'queued', cancel: 'canceled', stop: 'done' }[action] || j.state;
      if (action === 'retry') { delete j.error; delete j.error_code }
      touch(j); return structuredClone(j);
    },
    links: async text => ({ links: linksIn(text), options: [] }),
    probe: async url => { await wait(150); return { title: 'Coast road at night, full drive', site: site(url), thumbnail: art('#2b3a55', '#8a5a44'), duration: 754, kind: /list=/.test(url) ? 'playlist' : 'video', count: /list=/.test(url) ? 40 : null } },
    route: async (url, type) => route(url, type),
    rules: async () => ({ rules: tree.filter(f => f.rule).map(f => ({ id: f.id, folder: f.name, host: f.rule.host, type: f.rule.type, origin: f.rule.origin })) }),
    thumb: async q => q.job ? art('#31455f', '#a5694f') : /\.(mp4|jpg|gif)$/.test(q.path || '') ? art('#3a4a3a', '#c2a15a') : null,
    vault: async p => vault(p || ''),
    open: async () => { },
    folders: async () => snapshot(),
    async createFolder({ name, parent = null, rule, colour }) {
      if (folder(name)) throw new Error('A folder with that name is already there');
      const id = ++next; tree.push({ id, parent, name, order: tree.length, rule: rule?.kind === 'set' ? { host: rule.site, type: rule.type, origin: 'explicit' } : undefined, colour });
      return { id, tree: snapshot() };
    },
    async editFolder(id, { name, rule, colour }) {
      const f = tree.find(f => f.id === +id); if (!f) throw new Error('No such folder');
      if (name) f.name = name;
      if (colour !== undefined) f.colour = colour;
      if (rule) f.rule = rule.kind === 'set' ? { host: rule.site, type: rule.type, origin: 'explicit' } : undefined;
      return snapshot();
    },
    async removeFolder(id) { removed = tree.find(f => f.id === +id); tree = tree.filter(f => f !== removed); return { removed: 1, tree: snapshot() } },
    async restoreFolder() { if (!removed) throw new Error('Nothing to bring back'); tree.push(removed); removed = null; return snapshot() },
    prefs: async () => ({ ...prefs }),
    setPrefs: async x => (prefs = { ...prefs, ...x }),
    clipboard: async () => o.clipboard,
    permission: async k => perms[k] || 'denied',
    requestPermission: async k => (perms[k] = 'granted'),
    chooseFolder: async () => o.kind === 'web' ? null : { label: 'Movies/Stash' },
    settings: async () => ({ ...settings }),
    async setSettings(x) { settings = { ...settings, ...x }; try { sessionStorage.setItem('fake.settings', JSON.stringify(settings)) } catch { } return { ...settings } },
  };
  if (o.kind === 'android') host.openSystem = async () => { };
})();
