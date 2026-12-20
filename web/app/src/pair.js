// Pairing, for the web app only: the token printed by `download serve --pair` is asked for once.
import { $, IC, esc } from './util.js';
export function mount(el, host, msg, done) {
  el.classList.add('s-pair');
  el.innerHTML = `<div class="pc"><img src="assets/icon-192.png" alt=""><h1>stash</h1>
  <p>Pair this browser with stash on your computer. Run <code>download serve --pair</code> there and paste the token it prints.</p>
  <form autocomplete="off"><input name="t" placeholder="Paste the token" aria-label="Token" spellcheck="false" autocapitalize="off" inputmode="text"><button class="go" type="submit" aria-label="Pair">${IC.dl}</button></form>
  <div class="er" role="alert">${esc(msg || '')}</div></div>`;
  const f = $('form', el), i = $('input', el), er = $('.er', el);
  i.focus();
  f.onsubmit = async e => {
    e.preventDefault();
    const t = i.value.trim();
    if (!/^[0-9a-f]{64}$/i.test(t)) { er.textContent = 'A token is 64 letters and numbers, as `download serve --pair` printed it.'; return }
    er.textContent = '';
    try { await host.pair(t); done() } catch (x) { er.textContent = x.message === 'Pair this browser again' ? 'That token is not the one stash printed.' : x.message }
  };
}
