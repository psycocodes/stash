// The sound of the tunnel, from taking hold to dropping out. Home is silent. Everything is in A minor, the key of the marimba in the footer.
// tick() reads what the flight reports (dim, to, down) and plays what changed; a place is a loop of sixteen steps.
const FILES = ["band", "deep", "flick", "shutter", "bongo", "page", "vinyl", "needle", "cave", "snap"];
const hz = (m) => 440 * 2 ** ((m - 69) / 12), N = (i) => hz(57 + 12 * Math.floor(i / 5) + [0, 3, 5, 7, 10][((i % 5) + 5) % 5]);
const thin = (f) => Math.min(1, (300 / f) ** 1.2); // overtones shrink as notes rise, or they turn shrill
const row = (s) => s.split(" ").map((x) => (x === "." ? null : +x));

export function tunnel(ac, noise, outs) {
  const rec = {}, live = new Set(), last = { dim: 0, to: -1, down: false, live: 0 };
  let started = false, loading = false, flown = false, grabbed = 0, held = 0, crossed = -9, room, roll;

  // the way out: a soft top, some echo, a safety limit. `way` turns with the arrow and goes quiet as the page scrolls on
  const bus = ac.createGain(), top = ac.createBiquadFilter(), hall = ac.createConvolver(), wet = ac.createGain(), safe = ac.createDynamicsCompressor(), end = ac.createGain(), pan = ac.createStereoPanner(), way = ac.createGain();
  const n = (ac.sampleRate * 2.4) | 0, b = ac.createBuffer(2, n, ac.sampleRate);
  for (let c = 0; c < 2; c++) { const d = b.getChannelData(c); let y = 0; for (let i = 0; i < n; i++) (y += (Math.random() * 2 - 1 - y) * 0.35), (d[i] = y * (1 - i / n) ** 3.4); }
  hall.buffer = b, wet.gain.value = 0.24, top.type = "highshelf", top.frequency.value = 3800, top.gain.value = -7, safe.threshold.value = -5, safe.ratio.value = 12, safe.attack.value = 0.002, end.gain.value = 0;
  way.connect(pan).connect(bus).connect(top), top.connect(safe), top.connect(hall).connect(wet).connect(safe), safe.connect(end), outs.forEach((o) => end.connect(o));

  const env = (t, up, peak, down, to) => { const g = ac.createGain(); g.gain.setValueAtTime(0, t), g.gain.linearRampToValueAtTime(peak, t + up), g.gain.exponentialRampToValueAtTime(0.0001, t + up + down), g.connect(to); return g; };
  const osc = (type, f, t, d, to) => { const o = ac.createOscillator(); o.type = type, o.frequency.setValueAtTime(f, t), o.connect(to), o.start(t), o.stop(t + d + 0.05); return o; };
  const tone = (type, f, t, up, peak, down, to) => osc(type, f, t, up + down, env(t, up, peak, down, to));
  const slide = (type, a, z, t, d, v, to, up = 0.02) => osc(type, a, t, d, env(t, up, v, d, to)).frequency.exponentialRampToValueAtTime(z, t + d);
  const lp = (f, to) => { const q = ac.createBiquadFilter(); q.type = "lowpass", q.frequency.value = f, q.Q.value = 0, q.connect(to); return q; };
  const side = (p, to) => { const s = ac.createStereoPanner(); s.pan.value = p, s.connect(to); return s; };
  const kick = (t, v, to, f = 52) => osc("sine", f * 2.4, t, 0.3, env(t, 0.003, v, 0.26, to)).frequency.exponentialRampToValueAtTime(f, t + 0.08);
  const tick = (t, f, v, to, d = 0.02) => { const s = ac.createBufferSource(), q = ac.createBiquadFilter(); s.buffer = noise, q.type = "bandpass", q.frequency.value = f, s.connect(q).connect(env(t, 0.001, v, d, to)), s.start(t, Math.random()), s.stop(t + d + 0.06); };
  // a recording. Each is brought to the same loudness first (loudest 50 ms), so v means the same for all of them
  const load = (id) => fetch(`/snd/${id}.mp3`).then((r) => r.arrayBuffer()).then((x) => ac.decodeAudioData(x)).then((buffer) => {
    const d = buffer.getChannelData(0), w = (buffer.sampleRate * 0.05) | 0; let s = 0, m = 0;
    for (let i = 0; i < d.length; i++) (s += d[i] ** 2 - (i >= w ? d[i - w] ** 2 : 0)), (m = Math.max(m, s));
    rec[id] = { buffer, even: 0.25 / Math.sqrt(m / w + 1e-9) };
  });
  const R = (id, t, v, to, { rate = 1, cut = 6000, loop = false, fade = 0.02 } = {}) => {
    const r = rec[id]; if (!r) return;
    const s = ac.createBufferSource(), g = ac.createGain(); s.buffer = r.buffer, s.playbackRate.value = rate, s.loop = loop;
    g.gain.setValueAtTime(0, t), g.gain.linearRampToValueAtTime(v * r.even, t + fade), s.connect(g).connect(lp(cut, to)), s.start(t); return s;
  };
  const pad = (t, notes, d, v, to, a, z) => {
    const f = lp(a, to), g = ac.createGain(); f.frequency.setValueAtTime(a, t), f.frequency.exponentialRampToValueAtTime(z, t + d * 0.6);
    g.gain.setValueAtTime(0, t), g.gain.linearRampToValueAtTime(v, t + d * 0.35), g.gain.linearRampToValueAtTime(0, t + d), g.connect(f);
    notes.forEach((i, k) => (osc("sawtooth", N(i) * 0.998, t, d, side(-0.4 + k * 0.4, g)), osc("sawtooth", N(i) * 1.003, t, d, g)));
  };
  const I = {
    mar(t, i, v, to) { const f = N(i); tone("sine", f, t, 0.003, v, 0.42, to), tone("sine", f * 3.93, t, 0.002, v * 0.2 * thin(f), 0.06, to), tick(t, 700, v * 0.4, to); },
    kal(t, i, v, to) { const f = N(i); tone("sine", f, t, 0.003, v, 0.9, to), tone("triangle", f * 2, t, 0.002, v * 0.14, 0.3, to), tone("sine", f * 5.42, t, 0.001, v * 0.12 * thin(f), 0.06, to), tick(t, 1800, v * 0.2, to); },
    keys(t, i, v, to) { const f = N(i), c = tone("sine", f, t, 0.004, v * 0.9, 1.2, to); osc("sine", f, t, 1.2, env(t, 0.002, f * 1.3, 0.5, c.frequency)); },
    glass(t, i, v, to) { const f = N(i); tone("sine", f, t, 0.06, v * 0.6, 1.7, to), tone("sine", f * 1.004, t, 0.07, v * 0.45, 1.7, to), tone("sine", f * 2.01, t, 0.03, v * 0.1, 0.9, to); },
    pix(t, i, v, to) { tone("square", N(i), t, 0.002, v * 0.42, 0.14, lp(1900, to)); },
    bass(t, i, v, to) { const f = N(i - 10), q = lp(700, to); q.frequency.setTargetAtTime(220, t, 0.1), tone("sawtooth", f, t, 0.006, v * 0.55, 0.3, q), tone("sine", f, t, 0.006, v * 0.9, 0.32, to); },
  };
  const run = (name, notes, t, gap, v, to) => notes.forEach((i, k) => I[name](t + k * gap, i, v * (0.85 + 0.15 * Math.random()), to));

  // each number is the measured trim that brings a sound to the same loudness as its neighbours
  const PLAY = {
    grab: [1.2, (t, o) => R("band", t, 0.5, o, { rate: 1.15 })],
    cross: [0.842, (t, o) => { R("deep", t, 0.75, o); slide("sine", 90, 36, t, 1.3, 0.4, o, 0.1); }],
    arrive: [1.1, (t, o) => { kick(t, 0.6, o); I.bass(t, 0, 0.4, o); [5, 7, 9].forEach((i) => I.keys(t, i, 0.1, o)); }],
    letgo: [0.463, (t, o) => run("mar", [9, 7, 5, 4, 2, 0], t, 0.075, 0.28, o)],
    home: [0.713, (t, o) => [0, 2, 4, 5].forEach((i) => I.keys(t, i, 0.13, o))],
    leave: [1, (t, o) => slide("square", 420, 55, t, 0.9, 0.16, lp(1100, o))],
  };
  // a melody step: every fourth bar one note goes up, and notes sit a little left or right
  const lead = (mel, n, t, o, name, v) => { const i = mel[n % 16]; i != null && I[name](t, i + ((n >> 4) % 4 === 3 && n % 8 === 4 ? 1 : 0), v, side(((n * 3) % 7) / 10 - 0.3, o)); };
  const song = (mel, low, name, extra) => (n, t, o) => { n % 8 === 0 && kick(t, 0.42, o), n % 4 === 2 && tick(t, 3400, 0.05, o, 0.03), low[n % 16] != null && I.bass(t, low[n % 16], 0.26, o), lead(mel, n, t, o, name, 0.16), extra(n, t, o); };
  const game = (mel, low) => (n, t, o) => { lead(mel, n, t, o, "pix", 0.2), low[n % 16] != null && tone("triangle", N(low[n % 16] - 5), t, 0.003, 0.2, 0.16, o), n % 8 === 4 && tick(t, 1800, 0.12, o, 0.04), n % 64 === 60 && run("pix", [5, 7, 9, 10], t, 0.06, 0.16, o); };
  const pinMel = row("5 . 7 . 9 . 8 . 10 . 9 . 7 . 6 ."), pinLow = row("0 . . . 2 . . . 3 . . . 2 . . .");
  const ROOMS = {
    /* YouTube: funky bass and electric piano, a player button on the back beat */
    1: { bpm: 96, v: 0.949, play: song(row("0 . 3 . 2 . 0 . 4 . . 2 3 . 1 ."), row("0 . . 0 . . 3 . 0 . . 0 . 2 3 ."), "keys", (n, t, o) => { n % 16 === 6 && kick(t, 0.26, o), n % 8 === 4 && R("flick", t, 0.18, o, { cut: 2500 }); }) },
    /* Instagram: glassy notes, a shutter for a snare */
    2: { bpm: 96, v: 1.1, play: song(row("5 . . 7 . . 9 . . 7 . . 5 . 8 ."), row("0 . . . . . . . 3 . . . . . . ."), "glass", (n, t, o) => [0, 10].includes(n % 16) && R("shutter", t, 0.18, o, { cut: 2500 })) },
    /* X */
    3: { bpm: 105, v: 3.13, play: game(row("5 . . . . . 9 . . . . . . . 12 ."), row("0 . . . . . . . . . . . . . . .")) },
    /* Pinterest: marimba and thumb piano, a page turning */
    4: { bpm: 92, v: 0.723, play(n, t, o) { lead(pinMel, n, t, o, "kal", 0.26); const i = pinLow[n % 16]; i != null && I.mar(t, i - 5, 0.26, o), n % 16 === 11 && R("bongo", t, 0.16, o), [0, 8, 12].includes(n % 16) && R("page", t, 0.13, o, { cut: 2500 }); } },
    /* Tumblr: lazy electric piano on a worn record */
    6: { bpm: 96, v: 1.04, bed: ["vinyl", 0.2, 2600], play: song(row("0 . . . 2 . . . 4 . . . 3 . . ."), row("0 . . . . . . . 2 . . . . . . ."), "keys", (n, t, o) => { n % 16 === 0 && R("needle", t, 0.126, o, { cut: 1800 }), n % 8 === 0 && [2, 4].forEach((k) => I.keys(t + 0.02, k + ((n >> 3) % 2), 0.1, o)); }) },
    /* Reddit, Twitch and SoundCloud: pixel tunes, each at its own speed */
    7: { bpm: 132.3, v: 2.47, play: game(row("5 . 7 . 6 . 8 . 7 . 9 . 8 . 10 ."), row("0 . . . 0 . . . 3 . . . 2 . . .")) },
    8: { bpm: 138.6, v: 1.96, play: game(row("5 . . 8 . . 10 . . 8 . . 9 . 7 ."), row("0 . 0 . 3 . 0 . 0 . 0 . 5 . 3 .")) },
    14: { bpm: 100.8, v: 2.97, play: game(row("5 . . . . . 9 . 8 . . . . . 7 ."), row("0 . . . . . . . 3 . . . . . . .")) },
    /* TikTok: low swells, a snap far off */
    13: { bpm: 60, v: 0.649, bed: ["cave", 0.12, 700], play(n, t, o) { n % 16 === 0 && (pad(t, [[-5, 0, 2], [-7, -2, 1], [-5, -1, 3], [-8, -3, 0]][(n >> 4) % 4], 4.2, 0.11, o, 180, 900), kick(t, 0.4, o, 38)), n % 16 === 6 && R("snap", t, 0.14, o, { cut: 1200 }), n % 16 === 10 && I.glass(t, 9, 0.09, o); } },
  };

  // what is playing goes through a fader of its own, so the next thing can take its place
  const group = (v, to = way) => { const g = ac.createGain(); g.gain.value = v, g.connect(to); const o = { g, stop(f = 0.12) { live.delete(o), g.gain.cancelScheduledValues(ac.currentTime), g.gain.setTargetAtTime(0, ac.currentTime, f), setTimeout(() => (o.bed?.stop(), g.disconnect()), f * 6000); } }; live.add(o); return o; };
  const once = (id, loud = 1, to) => { const o = group(PLAY[id][0] * loud, to); PLAY[id][1](ac.currentTime + 0.01, o.g), setTimeout(() => live.has(o) && o.stop(0.3), 3500); };
  const hush = (f) => { [...live].forEach((o) => o.stop(f)), (room = roll = null); };
  const enter = (d) => { const r = ROOMS[d]; if (!r) return; const o = group(r.v); room = { r, o, n: 0, next: ac.currentTime + 0.06 }; if (r.bed) o.bed = R(r.bed[0], room.next, r.bed[1], o.g, { loop: true, cut: r.bed[2], fade: 0.8 }); o.g.gain.setTargetAtTime(r.v * 0.35, ac.currentTime + 7, 1.6); }; // it settles down once you are in it
  // a marimba roll that grows: the pull. when(k) is when note k comes, in seconds
  const growing = (v, count, when, play) => { roll = { o: group(v), t: ac.currentTime + 0.02, k: 0, count, when, play }; };
  const pull = (late) => growing(0.478, 18, (k) => late + 1.8 * (1 - (1 - k / 18) ** 1.6), (t, k, o) => I.mar(t, Math.floor(k / 2.4), 0.12 + k * 0.009, o));

  return function (x, loud, on) {
    const t = ac.currentTime, home = x.dim === 0 || x.dim === 5, now = { dim: x.dim, to: x.to, down: !!x.down, live: loud };
    end.gain.setTargetAtTime(on ? 0.65 : 0, t, 0.05), way.gain.setTargetAtTime(loud, t, 0.08), pan.pan.setTargetAtTime(Math.cos(x.ang || 0) * 0.45 * loud, t, 0.12);
    if (!loading && loud > 0.1) loading = true, FILES.forEach((f) => load(f).catch(() => {})); // nothing is fetched for someone who starts further down
    if (!started) started = true, Object.assign(last, now, { down: false, to: -1 });

    if (now.down && !last.down) { held = t, flown = true; if (home && x.to < 0) grabbed = t, hush(0.1), pull(0.3); }
    if (grabbed && (rec.band || t - grabbed > 0.3)) grabbed = 0, once("grab"); // the very first touch also starts the sound, so the recording can be a moment late
    if (!now.down && last.down && home && x.to < 0) { hush(0.1); if (t - held > 0.6) once("letgo"); }
    if (x.to >= 0 && x.to !== last.to) { // off to another place, or falling home
      const quick = t - crossed < 1.6; crossed = t;
      if (now.down) hush(0.2), once("cross", quick ? 0.5 : 1); else if (!home) hush(0.08), once("letgo");
    }
    if (x.dim !== last.dim) {
      if (now.down) { [...live].forEach((o) => o.stop(0.25)), once("arrive", t - crossed < 0.6 ? 0.6 : 1), room = roll = null; if (home) pull(0.8); else enter(x.dim); }
      else if (home && last.dim % 5) once("home"); else if (!home) enter(x.dim);
    }
    if (loud < 0.5 && last.live >= 0.5 && flown) hush(0.15), once("leave", 1, bus); // out of the tunnel. Only for someone who has heard it
    Object.assign(last, now);

    if (roll) { while (roll && roll.k < roll.count && roll.t + roll.when(roll.k) < t + 0.14) roll.play(Math.max(t, roll.t + roll.when(roll.k)), roll.k, roll.o.g), roll.k++; }
    if (room) { if (room.next < t) room.next = t + 0.03; while (room.next < t + 0.14) { if (on && loud > 0.1) room.r.play(room.n, room.next, room.o.g); room.n++, room.next += 15 / room.r.bpm; } }
  };
}
