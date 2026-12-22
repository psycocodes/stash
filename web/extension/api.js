// The user's own stash host: `download serve` on this computer (localhost HTTP, token from `download serve --pair`).
// Nothing here talks to any other server.
const api = globalThis.browser || globalThis.chrome;
export const DEFAULT_HOST = 'http://127.0.0.1:8765';
export async function config() {
  const c = await api.storage.local.get(['host', 'token']);
  return { host: (c.host || DEFAULT_HOST).replace(/\/+$/, ''), token: c.token || '' };
}
export function isLocal(u) {
  try { const x = new URL(u); return x.protocol === 'http:' && (x.hostname === '127.0.0.1' || x.hostname === 'localhost') } catch { return false }
}
async function call(method, path, body) {
  const { host, token } = await config();
  if (!token) throw Object.assign(new Error('Pair the extension first: open its options and paste the token that download serve --pair prints.'), { code: 'unpaired' });
  if (!isLocal(host)) throw Object.assign(new Error('The host must be on this computer (127.0.0.1 or localhost).'), { code: 'host' });
  let r;
  try {
    r = await fetch(host + '/v1' + path, { method, headers: { Authorization: 'Bearer ' + token, ...(body ? { 'Content-Type': 'application/json' } : {}) }, body: body ? JSON.stringify(body) : undefined });
  } catch { throw Object.assign(new Error('stash is not answering on ' + host + '. Is download serve running?'), { code: 'down' }) }
  let j = {}; try { j = await r.json() } catch { }
  if (r.status === 401) throw Object.assign(new Error('The token was not accepted. Pair again in the options.'), { code: 'unpaired' });
  if (!r.ok) throw Object.assign(new Error(j.error || 'stash answered ' + r.status), { code: r.status === 400 ? 'invalid' : 'error' });
  return j;
}
export const info = () => call('GET', '/info');
/** format: default | best | smallest | audio */
export async function stash(url, format = 'default') {
  const b = { url };
  if (format === 'best') { b.mode = 'video'; b.max_height = 'best' }
  else if (format === 'smallest') { b.mode = 'video'; b.max_height = 360 }
  else if (format === 'audio') b.mode = 'audio';
  const { job } = await call('POST', '/downloads', b);
  if (!job) throw Object.assign(new Error('stash does not support this link.'), { code: 'invalid' });
  return job;
}
/** Why a link cannot be stashed before asking the host, or null. */
export function refuse(url) {
  if (!url) return 'This tab has no link.';
  let u; try { u = new URL(url) } catch { return 'This is not a link.' }
  if (!/^https?:$/.test(u.protocol)) return 'Only web links (http and https) can be stashed. This is a browser page.';
  if (u.hostname === '127.0.0.1' || u.hostname === 'localhost') return 'This page is on your own computer.';
  return null;
}
