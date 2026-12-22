import { DEFAULT_HOST, localOrigin, connect } from './api.js';
const api = globalThis.browser || globalThis.chrome;
const f = document.getElementById('f'), h = document.getElementById('host'), t = document.getElementById('token'), msg = document.getElementById('msg');
api.storage.local.get(['host', 'token']).then(c => { h.value = c.host || DEFAULT_HOST; t.value = c.token || '' });

const code = text => Object.assign(document.createElement('code'), { textContent: text });
const say = (error, ...parts) => { msg.className = error ? 'err' : ''; msg.replaceChildren(...parts) };
const BAD_TOKEN = ['That token is not right. Run ', code('download serve --pair'), ' for a new one.'];

f.onsubmit = async e => {
  e.preventDefault();
  say(false);
  const host = localOrigin(h.value.trim() || DEFAULT_HOST), token = t.value.trim();
  if (!host) return say(true, 'Use an address on this computer, like http://127.0.0.1:8765.');
  if (!/^[0-9a-f]{64}$/i.test(token)) return say(true, ...BAD_TOKEN);
  // Firefox may hold the host permission back until asked, and only asks straight from a click.
  try { await api.permissions.request({ origins: ['http://127.0.0.1/*', 'http://localhost/*'] }) } catch { }
  await api.storage.local.set({ host, token });
  try {
    const folder = await connect();
    api.action.setTitle({ title: 'stash' });
    say(false, folder ? `Connected. Saves to ${folder}.` : 'Connected.');
  } catch (x) {
    if (x.state === 'token') say(true, ...BAD_TOKEN);
    else if (x.state === 'down') say(true, 'Nothing answered. Is ', code('download serve'), ' running?');
    else say(true, x.message);
  }
};
