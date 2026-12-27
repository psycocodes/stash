(() => {
const S = STASH, $ = q => document.querySelector(q), $$ = q => document.querySelectorAll(q), bar = $('#bar'), fly = $('#fly'), snd = $('#snd');
const sq = `<svg viewBox="0 0 22 26" aria-hidden="true">${S.ARW.map(([a, b]) => `<rect x="${1 + a * 4}" y="${1 + b * 4}" width="3.4" height="3.4" fill="currentColor"/>`).join('')}</svg>`;
$$('[data-mark]').forEach(m => m.innerHTML = sq); $$('[data-cta]').forEach(b => b.textContent = S.ctaLabel());
/* content, from the shared facts */
$('#short').textContent = S.WHY.short; $('#wants').innerHTML = S.WHY.wants.map(w => `<li>${w}</li>`).join(''); $('#pain').textContent = S.WHY.pain; $('#turn').textContent = S.WHY.turn;
{ const I = '#EDEBE5', R = '#D42A1E'; let o = ''; [['YouTube', 60, 200, 70], ['X', 120, 214, 150], ['Pinterest', 180, 190, 230], ['songs', 240, 222, 300], ['memes', 300, 206, 330]].forEach(([n, y, fx, fy], i) => {
  for (const x of [0, 280]) o += `<rect x="${x + .5}" y="${y - 12}" width="74" height="24" fill="none" stroke="${I}"/><text x="${x + 8}" y="${y + 5}">${n}</text>`;
  o += `<path d="M74 ${y}C150 ${y} 150 ${fy} ${fx} ${fy}" stroke="${I}77" fill="none" stroke-dasharray="3 3"/><rect x="${fx}" y="${fy - 5}" width="10" height="10" fill="${I}" transform="rotate(${i * 17} ${fx} ${fy})"/><path d="M354 ${y}C390 ${y} 390 180 420 180" stroke="${I}" fill="none"/>` });
  $('#ba').innerHTML = o + `<rect x="420" y="160" width="100" height="40" fill="${I}"/><text x="436" y="185" style="fill:#0B0B0C">stash</text><path d="M470 200V250" stroke="${R}" stroke-width="2"/><rect x="430" y="250" width="80" height="54" fill="none" stroke="${R}" stroke-width="2"/><text x="444" y="282">Vault</text>` }
$('#ways-t').innerHTML = S.WAYS.map(w => `<tr><td>${w.name}</td><td>${w.code ? `<code>${w.line}</code>` : w.line}</td><td>${w.where}</td></tr>`).join('');
$('#flow').innerHTML = S.RULES.map((r, i) => { const y = 40 + i * 80, d = `M260 ${y}H430`; return `<rect x=".5" y="${y - 18}" width="260" height="36" fill="none" stroke="#EDEBE5"/><text x="12" y="${y + 5}">${r.src}, ${r.type}</text><path class="ln" d="${d}"/><path class="run" d="${d}" style="animation-delay:${i * .7}s"/><rect x="430" y="${y - 20}" width="209" height="40" fill="none" stroke="#EDEBE5"/><rect x="426" y="${y - 3}" width="7" height="7" fill="#D42A1E"/><text x="446" y="${y + 5}">${r.folder}</text>` }).join('');
{ const d = S.device(), mine = S.BUILDS.find(b => b.id === d.build); $('#gnote').textContent = (d.note ? d.note + ' ' : '') + 'These are private test builds. ' + S.notLive;
  $('#builds').innerHTML = `<div class="cell pad mine"><p>For this device</p><h3>${mine ? mine.name : 'No build yet'}</h3><p>${mine ? mine.what + '.' : d.note || ''}</p>${mine ? `<a class="btn" href="#get" data-get>${S.ctaLabel()}</a>` : ''}</div>` + S.BUILDS.filter(b => b !== mine).map(b => `<a class="cell pad build" href="#get" data-get><b>${b.name}</b><small>${b.what}</small><span>${b.file}${b.size ? ', ' + b.size : ''}</span></a>`).join('') + '<div class="cell pad build"><b>Mac</b><small>No Mac build yet.</small></div>' }
$('#qs').innerHTML = S.FAQ.map(([q, a]) => `<div class="cell pad"><dt>${q}</dt><dd>${a}</dd></div>`).join(''); S.wireGets(); S.vertices();
/* sound */
const lab = () => { snd.setAttribute('aria-pressed', !SND.muted); snd.lastElementChild.textContent = SND.muted ? 'Sound off' : 'Sound on' }; lab();
snd.onclick = () => { SND.toggle(); lab() }; addEventListener('pointerdown', () => SND.wake()); addEventListener('keydown', () => SND.wake());
/* the flight tells us where it is; we fade it out as the thread takes over, and pause it once it is gone */
let hero = { phase: S.RM ? 'idle' : 'intro', night: true }, ended = false, paused = null;
addEventListener('message', e => { if (e.source !== fly.contentWindow || !e.data?.stash) return; hero = e.data; SND.st = hero; if (hero.down) SND.wake(); scroll() });
function scroll() { const q = Math.min(1, scrollY / (innerHeight * .14)), foot = $('#end').getBoundingClientRect().top, on = q >= 1;
  fly.style.opacity = 1 - q; fly.style.visibility = on ? 'hidden' : ''; SND.live = Math.max(0, 1 - scrollY / (innerHeight * .9));
  if (paused !== on) { paused = on; fly.contentWindow?.postMessage({ pause: on }, '*') }
  bar.classList.toggle('hide', hero.phase === 'intro' && q < .1); bar.classList.toggle('solid', scrollY > innerHeight * .8 || hero.dim > 0 || hero.to > 0); bar.classList.toggle('paper', foot < 58 || (q < .5 && !hero.night));
  const end = scrollY + innerHeight > document.documentElement.scrollHeight - 30; if (end && !ended) SND.file(); ended = end }
fly.addEventListener('load', () => { paused = null; scroll() }); addEventListener('scroll', scroll, { passive: true }); addEventListener('resize', scroll); scroll();
})();
