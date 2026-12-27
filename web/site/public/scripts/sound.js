/* The sound of the page. Everything is synthesised here; nothing is sampled.
   Each dimension of the tunnel has its own room and its own small loop that refers to the place:
   the camera shutter for Instagram, cork and paper for Pinterest, chip blips for Reddit's pixels, and so on.
   room: [seconds of tail, brightness], taken from the tunnel's own shape (sh in hero.js: wide and boxy rings long, round rings short). */
window.SND = (() => {
  const P = [0, 3, 5, 7, 10], hz = m => 440 * 2 ** ((m - 69) / 12), pent = (root, i) => hz(root + 12 * Math.floor(i / 5) + P[((i % 5) + 5) % 5]);
  let ac, out, dry, wet, conv, wind, windF, windG, low, lowG, pan, noise, vox, last = {}, step = 0, next = 0, timer;
  const s = { muted: false, st: { dim: 0, to: -1, tp: 0, v: 0, ang: 0, phase: 'intro' }, live: 1 };
  try { s.muted = localStorage.getItem('stash-sound') === 'off' } catch {}
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) s.muted = true;
  const DIMS = {
    0: { root: 38, bpm: 60, room: [2.2, .35], wind: 300 }, 5: { root: 50, bpm: 60, room: [1.6, .7], wind: 900 },
    /* YouTube: a dark cinema. Sub pulse, the click of a player button, a bright note as a video starts */
    1: { root: 36, bpm: 92, room: [2.6, .3], wind: 380, play(n, t) { n % 4 === 0 && kick(t, .5, 62); n % 8 === 6 && tap(t, 2600, .1); n % 16 === 8 && bell(t, pent(60, 2), .07, 'triangle', 1.1) } },
    /* Instagram: shutter (two curtains), then the soft double tap of a like */
    2: { root: 45, bpm: 84, room: [1.3, .7], wind: 700, play(n, t) { if (n % 16 === 0) { tap(t, 4200, .2); tap(t + .075, 2400, .16) } if (n % 16 === 10 || n % 16 === 11) pop(t, 420, .13); n % 4 === 2 && bell(t, pent(69, n / 4 | 0), .035, 'sine', 1.4) } },
    /* X: cold and wide. Telegraph ticks and a short bird chirp */
    3: { root: 40, bpm: 120, room: [3.2, .8], wind: 1500, play(n, t) { [0, 3, 4, 10].includes(n % 16) && tap(t, 5200, .07); if (n % 16 === 6) { chirp(t, 2100, 3100); chirp(t + .11, 2500, 3500) } } },
    /* Pinterest: a pin into cork, a rustle of paper, a music box */
    4: { root: 53, bpm: 96, room: [.9, .8], wind: 1000, play(n, t) { n % 8 === 0 && (tap(t, 900, .22), pop(t, 190, .16)); n % 16 === 12 && hiss(t, .16, 3600, .05); n % 2 === 0 && bell(t, pent(77, [0, 2, 4, 3, 5, 4, 2, 1][(n / 2) % 8]), .045, 'sine', .9) } },
    /* Tumblr: a worn record. Crackle and wavering keys */
    6: { root: 41, bpm: 76, room: [1.8, .3], wind: 420, play(n, t) { tap(t + Math.random() * .12, 3000 + Math.random() * 3000, .03); n % 4 === 0 && [0, 2, 4].forEach(k => bell(t, pent(53, k + (n / 4 | 0) % 3) * (1 + Math.random() * .006), .05, 'triangle', 1.2)) } },
    /* Reddit: pixels, so square waves; the climbing pair is an upvote */
    7: { root: 43, bpm: 132, room: [.7, .6], wind: 800, play(n, t) { chip(t, pent(67, [0, 2, 1, 3, 2, 4, 3, 5][n % 8]), .028, .07); if (n % 16 === 14) { chip(t, 660, .05, .06); chip(t + .07, 990, .05, .12) } n % 4 === 0 && chip(t, pent(43, 0), .05, .1) } },
    /* Twitch: a stream. Arcade bass and chat popping in at random */
    8: { root: 38, bpm: 140, room: [1.1, .5], wind: 600, play(n, t) { chip(t, hz(38 + (n % 8 > 5 ? 3 : 0)), .045, .09, 'sawtooth'); Math.random() < .45 && pop(t + Math.random() * .1, 700 + Math.random() * 900, .06); n % 4 === 2 && hiss(t, .04, 8000, .05) } },
    /* TikTok: a dance loop with left and right slightly apart, like its cyan and red edges */
    13: { root: 36, bpm: 128, room: [.6, .5], wind: 700, play(n, t) { n % 4 === 0 && kick(t, .7, 55); n % 4 === 2 && hiss(t, .05, 9000, .07); const f = pent(65, [0, 0, 3, 2, 4, 2, 1, 3][n % 8]); bell(t, f, .045, 'triangle', .25, -.8); bell(t + .018, f, .045, 'triangle', .25, .8) } },
    /* SoundCloud: a chord whose filter opens and shuts like a waveform */
    14: { root: 41, bpm: 100, room: [2, .5], wind: 500, play(n, t) { n % 2 === 0 && [0, 2, 4].forEach(k => swell(t, pent(53, k), .03, 400 + 1800 * Math.abs(Math.sin(n * .7)))); n % 8 === 0 && kick(t, .5, 50) } } };

  const node = (g, p) => { const o = ac.createGain(); o.gain.value = 0; if (p) { const q = ac.createStereoPanner(); q.pan.value = p; o.connect(q); q.connect(vox) } else o.connect(vox); return o };
  const env = (g, t, a, peak, d) => { g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(peak, t + a); g.gain.exponentialRampToValueAtTime(.0001, t + a + d) };
  const osc = (type, f, t, d, g) => { const o = ac.createOscillator(); o.type = type; o.frequency.setValueAtTime(f, t); o.connect(g); o.start(t); o.stop(t + d + .05); return o };
  function bell(t, f, v, type = 'sine', d = 1, p) { const g = node(0, p); env(g, t, .004, v, d); osc(type, f, t, d, g); const h = node(0, p); env(h, t, .002, v * .3, d * .4); osc('sine', f * 2.76, t, d * .4, h) }
  function chip(t, f, v, d, type = 'square') { const g = node(); g.gain.setValueAtTime(v, t); g.gain.setValueAtTime(v, t + d); g.gain.linearRampToValueAtTime(0, t + d + .01); osc(type, f, t, d, g) }
  function pop(t, f, v) { const g = node(); env(g, t, .003, v, .09); osc('sine', f, t, .1, g).frequency.exponentialRampToValueAtTime(f * 1.9, t + .06) }
  function chirp(t, a, b) { const g = node(); env(g, t, .012, .035, .08); osc('sine', a, t, .1, g).frequency.exponentialRampToValueAtTime(b, t + .07) }
  function kick(t, v, f) { const g = node(); env(g, t, .003, v * .5, .26); osc('sine', f * 2.6, t, .3, g).frequency.exponentialRampToValueAtTime(f, t + .08) }
  function swell(t, f, v, cut) { const g = node(), q = ac.createBiquadFilter(); q.type = 'lowpass'; q.frequency.value = cut; q.connect(g); env(g, t, .08, v, .5); osc('sawtooth', f, t, .6, q) }
  function hiss(t, d, f, v, to) { const n = ac.createBufferSource(), q = ac.createBiquadFilter(), g = node(); n.buffer = noise; n.loop = true; q.type = 'bandpass'; q.Q.value = .9; q.frequency.setValueAtTime(f, t); to && q.frequency.exponentialRampToValueAtTime(to, t + d); env(g, t, to ? d * .7 : .004, v, to ? d * .3 : d); n.connect(q).connect(g); n.start(t, Math.random()); n.stop(t + d + .1) }
  const tap = (t, f, v) => hiss(t, .025, f, v);

  function room([sec, bright]) { const n = ac.sampleRate * sec | 0, b = ac.createBuffer(2, n, ac.sampleRate); for (let c = 0; c < 2; c++) { const d = b.getChannelData(c); let y = 0; for (let i = 0; i < n; i++) { y += ((Math.random() * 2 - 1) - y) * bright; d[i] = y * (1 - i / n) ** 3 } } return b }
  function boot() {
    const A = window.AudioContext || window.webkitAudioContext; if (!A || ac) return; ac = new A();
    noise = ac.createBuffer(1, ac.sampleRate * 2, ac.sampleRate); noise.getChannelData(0).forEach((_, i, d) => d[i] = Math.random() * 2 - 1);
    out = ac.createGain(); out.gain.value = 0; const lim = ac.createDynamicsCompressor(); out.connect(lim).connect(ac.destination);
    pan = ac.createStereoPanner(); vox = ac.createGain(); vox.gain.value = 2.2; vox.connect(pan); dry = ac.createGain(); wet = ac.createGain(); wet.gain.value = .35; conv = ac.createConvolver(); conv.buffer = room(DIMS[0].room); pan.connect(dry).connect(out); pan.connect(conv).connect(wet).connect(out);
    wind = ac.createBufferSource(); wind.buffer = noise; wind.loop = true; windF = ac.createBiquadFilter(); windF.type = 'bandpass'; windF.Q.value = .7; windG = ac.createGain(); windG.gain.value = 0; wind.connect(windF).connect(windG).connect(pan); wind.start();
    low = ac.createOscillator(); low.type = 'sine'; lowG = ac.createGain(); lowG.gain.value = 0; low.connect(lowG).connect(pan); low.start(); timer = setInterval(tick, 60);
  }
  function tick() {
    if (ac.state !== 'running') return; const t = ac.currentTime, x = s.st, d = DIMS[x.dim] || DIMS[0], g = (p, v, k = .12) => p.setTargetAtTime(v, t, k), v = Math.min(1, Math.max(0, x.v));
    g(out.gain, s.muted || document.hidden ? 0 : 1.3, .08); g(pan.pan, Math.cos(x.ang) * .45 * s.live);
    g(windF.frequency, d.wind * (.7 + 2.2 * v)); g(windG.gain, s.live * (.008 + .06 * v)); g(low.frequency, hz(d.root) * (1 + .5 * v)); g(lowG.gain, s.live * (.025 + .04 * v));
    if (x.to >= 0 && last.to !== x.to) { const D = DIMS[x.to] || DIMS[0]; if (s.live > .1) hiss(t, .7, d.wind, .2 * s.live, D.wind * 5) }           /* into the portal: from this place's air to the next one's */
    if (last.dim !== undefined && last.dim !== x.dim) { if (last.room !== x.dim) conv.buffer = room(d.room); if (s.live > .1) { kick(t, .8 * s.live, hz(d.root)); bell(t, hz(d.root + 24), .08 * s.live, 'sine', 1.6) } step = 0; next = t + .1 } /* out of it: land on the new root */
    last = { dim: x.dim, to: x.to, room: x.dim };
    if (next < t) next = t + .03; while (next < t + .14) { if (d.play && s.live > .1 && !s.muted) d.play(step, next); step++; next += 30 / d.bpm }
  }
  s.wake = () => { if (s.muted) return; boot(); ac && ac.state === 'suspended' && ac.resume() };
  s.toggle = () => { s.muted = !s.muted; try { localStorage.setItem('stash-sound', s.muted ? 'off' : 'on') } catch {} s.wake(); return s.muted };
  /* the arrow lands in the folder: paper in, lid shut */
  s.file = () => { if (!ac || s.muted || ac.state !== 'running') return; const t = ac.currentTime; hiss(t, .22, 2600, .1, 700); kick(t + .2, .7, 70); bell(t + .24, hz(74), .06, 'sine', 1.2) };
   return s;
})();
