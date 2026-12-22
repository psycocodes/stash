#!/usr/bin/env node
// Makes stash's interface sounds (docs/UX-GUIDE.md, "Sound"), then measures the files and fails if one breaks the limits.
//   node design/sound/make.mjs            writes web/app/assets/sounds/*.wav and checks them
//   node design/sound/make.mjs --check    only checks the files already there
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const RATE = 44100, OUT = fileURLToPath(new URL('../../web/app/assets/sounds/', import.meta.url));
// One voice for all of them: a soft, damped tap. at = start (s), from/to = pitch (Hz), fall = decay time (s), vol = level against the loudest tap.
const SOUNDS = {
  tap: { len: .06, peak: -13, taps: [{ at: 0, from: 640, to: 500, fall: .011, vol: 1 }] },
  tick: { len: .045, peak: -17, taps: [{ at: 0, from: 760, to: 690, fall: .008, vol: 1 }] },
  stash: { len: .14, peak: -9, taps: [{ at: 0, from: 520, to: 390, fall: .030, vol: 1 }] },
  done: { len: .26, peak: -9, taps: [{ at: 0, from: 392, to: 384, fall: .034, vol: .75 }, { at: .095, from: 523, to: 515, fall: .042, vol: 1 }] },
  'all-done': { len: .36, peak: -9, taps: [{ at: 0, from: 392, to: 384, fall: .034, vol: .7 }, { at: .095, from: 523, to: 515, fall: .038, vol: .85 }, { at: .19, from: 392, to: 386, fall: .046, vol: 1 }] },
  fail: { len: .28, peak: -9, taps: [{ at: 0, from: 311, to: 302, fall: .036, vol: 1 }, { at: .12, from: 262, to: 247, fall: .044, vol: .9 }] },
};
const LIMITS = { len: .4, peak: -9, edge: 2, centroid: [200, 900] }; // s, dBFS, 16-bit steps at the first and last sample, Hz

const ease = x => .5 - .5 * Math.cos(Math.PI * Math.min(1, Math.max(0, x)));
function synth({ len, peak, taps }) {
  const n = Math.round(len * RATE), s = new Float64Array(n);
  for (const { at, from, to, fall, vol } of taps) {
    let phase = 0;
    for (let i = Math.round(at * RATE), t = 0; i < n; i++, t += 1 / RATE) {
      phase += 2 * Math.PI * (to + (from - to) * Math.exp(-t / .02)) / RATE;
      // 5 ms in, so there is no click. The overtone fades twice as fast, which keeps the end dull.
      s[i] += vol * ease(t / .005) * Math.exp(-t / fall) * (Math.sin(phase) + .22 * Math.exp(-t / fall) * Math.sin(2 * phase));
    }
  }
  const gain = 10 ** (peak / 20) / s.reduce((m, v) => Math.max(m, Math.abs(v)), 0);
  return s.map((v, i) => v * gain * ease((n - 1 - i) / (.02 * RATE))); // 20 ms out, down to zero
}
function wav(s) {
  const b = Buffer.alloc(44 + s.length * 2);
  b.write('RIFF', 0); b.writeUInt32LE(36 + s.length * 2, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16);
  b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22); b.writeUInt32LE(RATE, 24); b.writeUInt32LE(RATE * 2, 28); b.writeUInt16LE(2, 32); b.writeUInt16LE(16, 34);
  b.write('data', 36); b.writeUInt32LE(s.length * 2, 40);
  s.forEach((v, i) => b.writeInt16LE(Math.round(v * 32767), 44 + i * 2));
  return b;
}
function measure(b) {
  assert.deepEqual([b.readUInt16LE(22), b.readUInt32LE(24), b.readUInt16LE(34)], [1, RATE, 16], 'mono, 44.1 kHz, 16-bit');
  const n = (b.length - 44) / 2, s = Float64Array.from({ length: n }, (_, i) => b.readInt16LE(44 + i * 2)), top = s.reduce((m, v) => Math.max(m, Math.abs(v)), 0);
  let sum = 0, all = 0; // spectral centroid by plain Fourier sums, 20 Hz steps up to 8 kHz
  for (let f = 20; f <= 8000; f += 20) { let re = 0, im = 0; for (let i = 0; i < n; i++) { const a = 2 * Math.PI * f * i / RATE; re += s[i] * Math.cos(a); im += s[i] * Math.sin(a) } const m = Math.hypot(re, im); sum += f * m; all += m }
  return { ms: n / RATE * 1000, peak: 20 * Math.log10(top / 32768), first: s[0], last: s[n - 1], step: s.reduce((m, v, i) => i ? Math.max(m, Math.abs(v - s[i - 1])) : 0, 0) / top, centroid: sum / all, kB: b.length / 1000 };
}

mkdirSync(OUT, { recursive: true });
for (const [name, def] of Object.entries(SOUNDS)) {
  const file = `${OUT}${name}.wav`;
  if (!process.argv.includes('--check')) writeFileSync(file, wav(synth(def)));
  const m = measure(readFileSync(file));
  console.log(name.padEnd(9), `${m.ms.toFixed(0)} ms  peak ${m.peak.toFixed(1)} dBFS  first ${m.first} last ${m.last}  biggest step ${(m.step * 100).toFixed(1)}% of peak  centroid ${m.centroid.toFixed(0)} Hz  ${m.kB.toFixed(1)} kB`);
  assert(m.ms <= LIMITS.len * 1000 && m.peak <= LIMITS.peak, `${name}: too long or too loud`);
  assert(Math.abs(m.first) <= LIMITS.edge && Math.abs(m.last) <= LIMITS.edge && m.step < .15, `${name}: would click`);
  assert(m.centroid > LIMITS.centroid[0] && m.centroid < LIMITS.centroid[1], `${name}: too thin or too dull`);
}
