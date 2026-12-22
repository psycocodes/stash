// Right-click a link: "Stash link" sends it to stash on this computer. The toolbar badge says how it went.
const api = globalThis.browser || globalThis.chrome;
const DEFAULT_HOST = 'http://127.0.0.1:8765';
function menus() { api.contextMenus.removeAll(() => api.contextMenus.create({ id: 'stash-link', title: 'Stash link', contexts: ['link'] })) }
api.runtime.onInstalled.addListener(menus);
api.runtime.onStartup.addListener(menus);
function badge(text, colour) {
  api.action.setBadgeBackgroundColor({ color: colour });
  api.action.setBadgeText({ text });
  setTimeout(() => api.action.setBadgeText({ text: '' }), 4000);
}
api.contextMenus.onClicked.addListener(async info => {
  if (info.menuItemId !== 'stash-link' || !info.linkUrl) return;
  try {
    if (!/^https?:\/\//i.test(info.linkUrl)) throw new Error('not a web link');
    const c = await api.storage.local.get(['host', 'token']);
    const host = (c.host || DEFAULT_HOST).replace(/\/+$/, '');
    if (!c.token) { api.runtime.openOptionsPage(); throw new Error('not paired') }
    const u = new URL(host);
    if (u.protocol !== 'http:' || !['127.0.0.1', 'localhost'].includes(u.hostname)) throw new Error('host is not local');
    const r = await fetch(host + '/v1/downloads', { method: 'POST', headers: { Authorization: 'Bearer ' + c.token, 'Content-Type': 'application/json' }, body: JSON.stringify({ url: info.linkUrl }) });
    if (!r.ok || !(await r.json()).job) throw new Error('refused');
    badge('✓', '#2a7a5a');
  } catch (e) { badge('!', '#E5484D') }
});
