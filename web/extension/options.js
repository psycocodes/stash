import { DEFAULT_HOST, isLocal, info } from './api.js';
const api = globalThis.browser || globalThis.chrome;
const f = document.getElementById('f'), h = document.getElementById('host'), t = document.getElementById('token'), msg = document.getElementById('msg');
api.storage.local.get(['host', 'token']).then(c => { h.value = c.host || DEFAULT_HOST; t.value = c.token || '' });
f.onsubmit = async e => {
  e.preventDefault();
  const host = (h.value.trim() || DEFAULT_HOST).replace(/\/+$/, ''), token = t.value.trim();
  msg.className = '';
  if (!isLocal(host)) { msg.className = 'err'; msg.textContent = 'The host must be http://127.0.0.1 or http://localhost with its port.'; return }
  if (!/^[0-9a-f]{64}$/i.test(token)) { msg.className = 'err'; msg.textContent = 'A token is 64 letters and numbers, as download serve --pair printed it.'; return }
  // Firefox asks for the host permission at run time; Chromium already has it.
  try { await api.permissions?.request?.({ origins: ['http://127.0.0.1/*', 'http://localhost/*'] }) } catch { }
  await api.storage.local.set({ host, token });
  try { const i = await info(); msg.className = 'ok'; msg.textContent = `Paired with stash ${i.version}. It saves to ${i.folder}.` }
  catch (x) { msg.className = 'err'; msg.textContent = x.message }
};
