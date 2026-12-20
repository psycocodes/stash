// The toolbar popup: the current tab's link as one folder-tab card. Checking (pulsing skeleton), valid (ball),
// invalid ("Can't stash this link", the reason, the link, Close). Stash sends it to stash on this computer.
import { info, stash, refuse, config } from './api.js';
const api = globalThis.browser || globalThis.chrome;
const m = document.getElementById('m');
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const LINK = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/></svg>';
const MARBLES = ['linear-gradient(150deg,#ff7a59,#a23c8f)', 'linear-gradient(150deg,#2fd6a0,#1a6fb0)', 'linear-gradient(150deg,#ff8a5e,#7c3aed)', 'linear-gradient(150deg,#7fa8ff,#2a3a8a)', 'linear-gradient(150deg,#ffc466,#b0502a)', 'linear-gradient(150deg,#b08cff,#3a2a7a)'];
const marble = k => MARBLES[[...String(k)].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7 * 977 + 1) % MARBLES.length];
const FORMATS = [['default', 'Default'], ['best', 'Best'], ['smallest', 'Smallest'], ['audio', 'Audio']];
const LABEL = { default: 'Stash', best: 'Stash best', smallest: 'Stash smallest', audio: 'Stash audio' };
let format = 'default', url = '', title = '', folder = '';

function flap(W, tw) { const x1 = tw - 46, x2 = tw; return `<svg class="flap" width="${W}" height="50" viewBox="0 0 ${W} 50" aria-hidden="true"><path d="M0 50V18Q0 0 18 0H${x1}C${x1 + 28} 0 ${x2 - 28} 26 ${x2} 26H${W - 20}Q${W} 26 ${W} 46V50Z"/></svg>` }
function fitFlaps() {
  document.querySelectorAll('.card .body').forEach(b => { const W = b.clientWidth, tx = b.querySelector('.tabt'); const f = b.querySelector('.flap'); if (!W || !f) return; const tw = tx ? Math.min(W - 40, Math.ceil(tx.offsetLeft + tx.offsetWidth) + 14 + 46) : 180; f.outerHTML = flap(W, tw) });
}
const host = u => { try { return new URL(u).hostname.replace(/^www\./, '') } catch { return '' } };
function card({ sk, bad, t, why, head }) {
  if (sk) return `<div class="card sk" aria-label="Checking the link"><div class="th"><span class="ball"></span></div><div class="body"><svg class="flap"></svg><i style="width:120px;height:14px"></i><i style="width:84px;height:10px;margin-top:8px"></i><i style="width:270px;height:16px;margin-top:16px"></i><i style="width:190px;height:16px;margin-top:8px"></i></div></div>`;
  const bg = marble(url);
  return `<div class="card"><div class="th"><div class="bg" style="background:${bad ? '#2a2a2e' : bg}"></div><div class="glass"></div><span class="ball" style="background:${bad ? 'radial-gradient(50% 50% at 35% 30%,#fff,#cfcfcf 40%,#5a5a5a 85%)' : bg}"></span></div>
  <div class="body"><svg class="flap"></svg><div class="tabt"><b>${LINK}<span>${esc(bad ? (head || 'Can\u2019t stash this link') : host(url))}</span></b><small>${esc(bad ? (host(url) || 'this tab') : 'to stash on this computer')}</small></div>
  ${bad ? `<div class="why">${esc(why)}</div><div class="lnk">${esc(url || '(no link)')}</div>` : `<div class="title">${esc(t || url)}</div>`}</div></div>`;
}
function show(html) { m.innerHTML = html; fitFlaps() }
function invalid(why, extra = '', head) {
  show(card({ bad: true, why, head }) + `<div class="two">${extra}<button class="${extra ? 'ghost' : 'dl'}" id="close">Close</button></div>`);
  document.getElementById('close').onclick = () => window.close();
  const s = document.getElementById('setup'); if (s) s.onclick = () => { api.runtime.openOptionsPage(); window.close() };
}
function ready() {
  show(card({ t: title }) + `<div class="opts" role="radiogroup" aria-label="Format">${FORMATS.map(([k, l]) => `<button class="seg${k === format ? ' on' : ''}" data-f="${k}" role="radio" aria-checked="${k === format}">${l}</button>`).join('')}</div>
  <div class="foot"><span>Saves to <b>${esc(folder || 'stash')}</b></span><button id="opt">Options ›</button></div><button class="dl" id="go">${LABEL[format]}</button>`);
  m.querySelectorAll('[data-f]').forEach(b => b.onclick = () => { format = b.dataset.f; ready() });
  document.getElementById('opt').onclick = () => api.runtime.openOptionsPage();
  const go = document.getElementById('go');
  go.onclick = async () => {
    go.disabled = true; go.textContent = 'Stashing…';
    try { await stash(url, format); go.disabled = false; go.innerHTML = 'Stashed <small>in the Queue</small>'; setTimeout(() => window.close(), 1100) }
    catch (e) { if (e.code === 'invalid') invalid(e.message); else { go.disabled = false; go.textContent = LABEL[format]; showErr(e) } }
  };
}
function showErr(e) {
  const head = e.code === 'down' ? 'stash isn\u2019t answering' : 'Set up stash first';
  if (e.code === 'unpaired' || e.code === 'down' || e.code === 'host') invalid(e.message, '<button class="dl" id="setup">Set up stash</button>', head);
  else invalid(e.message);
}
(async () => {
  show(card({ sk: true }) + `<div class="foot"><span>Checking the link</span><span></span></div><button class="dl" disabled>Stash</button>`);
  const [tab] = await api.tabs.query({ active: true, currentWindow: true });
  url = tab?.url || ''; title = tab?.title || '';
  const no = refuse(url);
  if (no) return invalid(no);
  try { const i = await info(); folder = i.folder; ready() } catch (e) { showErr(e) }
})();
