// window.stashHost for the web app: the /v1 API of the `stash serve` that served this page.
// The token comes from `stash serve --pair` and stays in this browser's localStorage.
const TOKEN = 'stash.token', SETTINGS = 'stash.settings';
const DEFAULTS = { atOnce: 3, wifiOnly: false, background: true, tabBar: 'island', onboarded: false };

export function httpHost() {
  let token = localStorage.getItem(TOKEN) || '';
  async function call(method, path, body) {
    const headers = { Authorization: 'Bearer ' + token };
    if (body !== undefined) headers['Content-Type'] = 'application/json';
    let r;
    try { r = await fetch('/v1' + path, { method, headers, body: body === undefined ? undefined : JSON.stringify(body), cache: 'no-store' }) }
    catch { throw new Error('stash on your computer is not answering. Is `stash serve` still running?') }
    let j = {};
    try { j = await r.json() } catch { }
    if (r.status === 401) { dispatchEvent(new CustomEvent('stash:unpaired')); throw new Error('Pair this browser again') }
    if (!r.ok) throw new Error(j.error || 'Something went wrong (' + r.status + ')');
    return j;
  }
  const q = o => '?' + new URLSearchParams(o).toString();
  const host = {
    kind: 'web',
    paired: () => !!token,
    async pair(t) {
      const prev = token; token = String(t || '').trim();
      try { const i = await call('GET', '/info'); localStorage.setItem(TOKEN, token); return i }
      catch (e) { token = prev; throw e }
    },
    unpair() { token = ''; localStorage.removeItem(TOKEN) },
    info: () => call('GET', '/info'),
    /** One link (`url`) or a text with several (`text`): {job, jobs, skipped}. */
    submit: ({ url, text, mode, max_height, folder, playlist }) => call('POST', '/downloads', { url, text, mode, max_height, folder, playlist }),
    links: text => call('POST', '/links', { text }),
    probe: url => call('GET', '/probe' + q({ url })),
    route: (url, type) => call('GET', '/route' + q({ url, type: type || '' })),
    rules: () => call('GET', '/rules'),
    starterFolders: () => call('POST', '/folders/starter', {}),
    restoreFolder: () => call('POST', '/folders/restore', {}),
    async control(id, action) { const j = await call('POST', `/downloads/${id}/${action}`, {}); return j.job || j },
    changes: (since, waitMs) => call('GET', '/changes' + q({ since: since || 0, wait: waitMs || 0 })),
    vault: path => call('GET', '/vault' + q({ path: path || '' })),
    async open(path) {
      const r = await fetch('/v1/vault/file' + q({ path }), { headers: { Authorization: 'Bearer ' + token } });
      if (!r.ok) throw new Error('That file is not there any more');
      const url = URL.createObjectURL(await r.blob()), a = document.createElement('a');
      a.href = url; a.download = path.split('/').pop(); document.body.appendChild(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 30000);
    },
    /** A small picture of a Vault file ({path}) or a job ({job}) as a blob: URL, or null. */
    async thumb(of) {
      try { const r = await fetch('/v1/thumb' + q(of), { headers: { Authorization: 'Bearer ' + token } }); return r.status === 200 ? URL.createObjectURL(await r.blob()) : null } catch { return null }
    },
    folders: () => call('GET', '/folders'),
    createFolder: o => call('POST', '/folders', o),
    editFolder: (id, o) => call('POST', '/folders/' + id, o),
    removeFolder: (id, keep) => call('DELETE', `/folders/${id}?keep=${keep ? 1 : 0}`),
    prefs: () => call('GET', '/prefs'),
    async setPrefs(o) { const cur = await call('GET', '/prefs'); return call('POST', '/prefs', { ...cur, ...o }) },
    async clipboard() {
      // Only read when the browser already allows it: never pop a permission prompt on entry.
      try {
        const p = await navigator.permissions?.query({ name: 'clipboard-read' });
        if (p && p.state === 'granted') return (await navigator.clipboard.readText()) || '';
      } catch { }
      return '';
    },
    async permission(kind) {
      if (kind === 'notifications') return typeof Notification == 'undefined' ? 'denied' : ({ granted: 'granted', denied: 'denied' }[Notification.permission] || 'ask');
      if (kind === 'storage') return (await navigator.storage?.persisted?.()) ? 'granted' : 'granted';
      return 'denied';
    },
    async requestPermission(kind) {
      if (kind === 'notifications') {
        if (typeof Notification == 'undefined') return 'denied';
        const r = await Notification.requestPermission();
        return { granted: 'granted', denied: 'denied' }[r] || 'ask';
      }
      if (kind === 'storage') { try { await navigator.storage?.persist?.() } catch { } return 'granted' }
      return 'denied';
    },
    chooseFolder: async () => null,
    async settings() { try { return { ...DEFAULTS, ...JSON.parse(localStorage.getItem(SETTINGS) || '{}') } } catch { return { ...DEFAULTS } } },
    async setSettings(o) { const s = { ...(await host.settings()), ...o }; localStorage.setItem(SETTINGS, JSON.stringify(s)); return s },
  };
  return host;
}
