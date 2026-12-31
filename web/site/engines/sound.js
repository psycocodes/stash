/* The sound of the page: clicks, the thread, the big word in the footer. The tunnel has its own file. */
import { tunnel } from "./tunnel.js";
window.SND = (() => {
  const hz = m => 440 * 2 ** ((m - 69) / 12);
  let ac, clean, hall, out, by, ear, heard, noise, vox, fly;
  const s = { muted: false, st: { dim: 0, to: -1, ang: 0 }, live: 1 };
  try { s.muted = localStorage.getItem('stash-sound') === 'off' } catch {}
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) s.muted = true;
  let near = null; // set while a sound should be close by and dry, not out in the tunnel
  const close = fn => { near = by; fn(); near = null };
  const node = (g, p) => { const to = near || vox; const o = ac.createGain(); o.gain.value = 0; if (p) { const q = ac.createStereoPanner(); q.pan.value = p; o.connect(q); q.connect(to) } else o.connect(to); return o };
  const env = (g, t, a, peak, d) => { g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(peak, t + a); g.gain.exponentialRampToValueAtTime(.0001, t + a + d) };
  const osc = (type, f, t, d, g) => { const o = ac.createOscillator(); o.type = type; o.frequency.setValueAtTime(f, t); o.connect(g); o.start(t); o.stop(t + d + .05); return o };
  function bell(t, f, v, type = 'sine', d = 1, p) { const g = node(0, p); env(g, t, .004, v, d); osc(type, f, t, d, g); const h = node(0, p); env(h, t, .002, v * .3, d * .4); osc('sine', f * 2.76, t, d * .4, h) }
  function pop(t, f, v) { const g = node(); env(g, t, .003, v, .09); osc('sine', f, t, .1, g).frequency.exponentialRampToValueAtTime(f * 1.9, t + .06) }

  function room([sec, bright]) { const n = ac.sampleRate * sec | 0, b = ac.createBuffer(2, n, ac.sampleRate); for (let c = 0; c < 2; c++) { const d = b.getChannelData(c); let y = 0; for (let i = 0; i < n; i++) { y += ((Math.random() * 2 - 1) - y) * bright; d[i] = y * (1 - i / n) ** 3 } } return b }
  function boot() {
    const A = window.AudioContext || window.webkitAudioContext; if (!A || ac) return; ac = new A(); ac.onstatechange = () => s.changed?.();
    for (const id of ['cap', 'tap']) fetch(`/snd/${id}.mp3`).then(r => r.arrayBuffer()).then(b => ac.decodeAudioData(b)).then(b => rec[id] = b, () => {});
    noise = ac.createBuffer(1, ac.sampleRate * 2, ac.sampleRate); noise.getChannelData(0).forEach((_, i, d) => d[i] = Math.random() * 2 - 1);
    out = ac.createGain(); out.gain.value = 0; const lim = ac.createDynamicsCompressor(); out.connect(lim).connect(ac.destination);
    ear = ac.createAnalyser(); ear.fftSize = 512; ear.smoothingTimeConstant = .7; ear.minDecibels = -75; ear.maxDecibels = -18; heard = new Uint8Array(ear.frequencyBinCount); out.connect(ear);
    clean = ac.createGain(); clean.connect(ac.destination); clean.connect(ear);
    hall = ac.createConvolver(); hall.buffer = room([1.6, .45]); const far = ac.createGain(); far.gain.value = .3; hall.connect(far).connect(clean);
    vox = ac.createGain(); vox.gain.value = 2.2; vox.connect(out); by = ac.createGain(); by.gain.value = 2.2; by.connect(out);
    const wet = ac.createGain(), conv = ac.createConvolver(), send = ac.createGain(); wet.gain.value = .35; send.gain.value = .1; conv.buffer = room([2.2, .35]); vox.connect(conv); by.connect(send).connect(conv); conv.connect(wet).connect(out);
    fly = tunnel(ac, noise, [ac.destination, ear]); setInterval(tick, 60);
  }
  function tick() {
    if (ac.state !== 'running') return; const on = !s.muted && !document.hidden;
    out.gain.setTargetAtTime(on ? 1.3 : 0, ac.currentTime, .08); fly(s.st, s.live, on);
  }
  const live = () => ac?.state === 'running' && !s.muted;
  /* what a press adds to the tap of every click: a main button leaves a short low note; an answer goes up when it opens, down when it shuts */
  s.press = kind => live() && close(() => {
    const t = ac.currentTime + .004;
    if (kind === 'go') { pop(t, 150, .055); bell(t + .02, hz(62), .022, 'sine', .4) } else { const up = kind === 'open'; bell(t, hz(up ? 62 : 69), .02, 'sine', .12); bell(t + .06, hz(up ? 69 : 62), .02, 'sine', .22) }
  });
  /* recordings and the marimba skip the limiter, which would flatten a snap and push up everything quiet */
  const rec = {}, play = (id, v, rate = 1) => { if (!live() || !rec[id]) return; const n = ac.createBufferSource(), g = ac.createGain(); n.buffer = rec[id]; n.playbackRate.value = rate; g.gain.value = v; n.connect(g).connect(clean); n.start() };
  const about = () => .93 + Math.random() * .14;
  s.spark = () => play('tap', .031 * about(), about());  /* every click, each a little different */
  s.snap = () => play('cap', .37);                       /* the arrow goes into the button: a cap pushed onto a pen */
  /* the big word in the footer is a marimba in A minor. The notes climb while the clicks keep coming, then turn round.
     full (0 to 3) is how far quick clicking has built it up. Nothing goes above E5 and the bright overtone shrinks as notes rise, or it turns shrill */
  const bar = (i, t, v, side) => {
    let m = 57 + 12 * Math.floor(i / 5) + [0, 3, 5, 7, 10][(i % 5 + 5) % 5]; while (m > 76) m -= 12;
    const f = hz(m), g = ac.createGain(), q = ac.createBiquadFilter(), p = ac.createStereoPanner(); g.gain.value = .13 * v * (.94 + Math.random() * .12); q.type = 'lowpass'; q.frequency.value = 2800; q.Q.value = 0; p.pan.value = side; g.connect(q).connect(p); p.connect(clean); p.connect(hall);
    const part = (f, up, v, d) => { const e = ac.createGain(); env(e, t, up, v, d); e.connect(g); osc('sine', f, t, d, e) }; part(f, .004, 1.1, .45); part(f * 3.93, .003, .22 * Math.min(1, (260 / f) ** 1.3), .06);
    const n = ac.createBufferSource(), k = ac.createBiquadFilter(), e = ac.createGain(); n.buffer = noise; k.type = 'bandpass'; k.frequency.value = 700; env(e, t, .002, .35, .02); n.connect(k).connect(e).connect(g); n.start(t, Math.random()); n.stop(t + .1);
  };
  s.climb = (count, full, side) => {
    if (s.muted) return; s.wake(); if (!ac) return; if (ac.state !== 'running') return void ac.resume().then(() => live() && s.climb(count, full, side));
    const c = count % 16, n = c < 9 ? c : 16 - c, t = ac.currentTime + .005; bar(n, t, 1 - .1 * full, side);
    if (full > 0) bar(n + 5, t + .012, .3, side); if (full > 1 && count % 2 === 0) bar(-5, t, .65, 0); if (full > 2) [2, 4, 6].forEach((k, i) => bar(k + n % 3, t + .09 + i * .065, .17, -side));
  };
  /* the thread is the same marimba. Pulling it tighter walks up the scale and easing off walks down, one note a step */
  let step = 0, walked = 0, tugs = 0, tugged = -9;
  s.pull = tight => {
    if (!live()) return; const n = Math.round(Math.min(1, tight) * 8), t = ac.currentTime; if (n === step || t - walked < .055) return;
    step = n; walked = t; bar(n, t + .004, .26 + .03 * n, 0);
  };
  /* let go: a plucked string (Karplus-Strong), longer is lower and further is louder, with the notes of the pull tumbling back down over it.
     Tugs close together climb and build up, as clicks on the word do. Where it was held (at, 0 to 1) takes overtones away, as on a guitar */
  const NOTES = [38, 40, 43, 45, 48, 50, 52, 55, 57, 60, 62, 64], strings = {}; let plucked = 0;
  s.pluck = (len, force, side = 0, at = .3) => {
    if (!live() || ac.currentTime - plucked < .03) return; const t = plucked = ac.currentTime, f = hz(NOTES[Math.round(Math.min(1, Math.max(0, 1 - (len - 80) / 1300)) * 11)]), hard = Math.min(1, force / 110);
    side = Math.max(-.7, Math.min(.7, side)); tugs = t - tugged < 2.4 ? tugs + 1 : 0; tugged = t;
    for (let k = 1, n = step - 2; n > 0 && k < 4; k++, n -= 2) bar(n, t + .05 + k * .07, .3 - .06 * k, side); step = 0; s.climb(tugs, Math.min(3, tugs >> 1), side);
    const buf = strings[f] ??= (() => { const n = Math.round(ac.sampleRate / f), T = ac.sampleRate * 2.4 | 0, o = ac.createBuffer(1, T, ac.sampleRate), d = o.getChannelData(0), l = new Float32Array(n); let z = 0, m = 0; for (let k = 0; k < n; k++) m += l[k] = z = z * .6 + (Math.random() * 2 - 1) * .4; for (let k = 0; k < n; k++) l[k] -= m / n; for (let k = 0; k < T; k++) { const p = k % n; d[k] = l[p] * Math.min(1, (T - k) / 4800); l[p] = (l[p] + l[(p + 1) % n]) * .4985 } return o })();
    const src = ac.createBufferSource(), comb = ac.createDelay(.05), cut = ac.createGain(), lp = ac.createBiquadFilter(), g = node(0, side);
    src.buffer = buf; comb.delayTime.value = Math.min(at, 1 - at) / f; cut.gain.value = -.7;
    lp.type = 'lowpass'; lp.frequency.setValueAtTime(700 + 1300 * hard, t); lp.frequency.setTargetAtTime(500, t, .35); g.gain.value = .02 + .03 * hard;
    src.connect(lp); src.connect(comb).connect(cut).connect(lp); lp.connect(g); src.start(t);
  };
  /* how loud five bands are, 0 to 1, for the bars in the button; nothing while silent */
  s.bars = () => { if (!live()) return null; ear.getByteFrequencyData(heard); return [[1, 2], [2, 4], [4, 8], [8, 20], [20, 60]].map(([a, b]) => { let m = 0; for (let k = a; k < b; k++) m = Math.max(m, heard[k]); return m / 255 }) };
  /* browsers keep sound off until the first press, so on() says what can be heard and not what was asked for. changed() is called when that changes */
  s.on = () => !!live();
  s.wake = () => { if (s.muted) return; boot(); ac && ac.state !== 'running' && ac.resume().catch(() => {}) };
  s.set = on => { s.muted = !on; try { localStorage.setItem('stash-sound', on ? 'on' : 'off') } catch {} s.wake(); s.changed?.() };
  return s;
})();
