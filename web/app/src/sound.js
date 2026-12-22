// The interface sounds, on the web host only: the Android app plays them itself (docs/UX-GUIDE.md 6).
import { sounder } from './logic.js';

let ac = null, on = () => false;
const clips = {};
function unlock() {
  if (!on()) return;
  if (!ac) {
    try { if (navigator.audioSession) navigator.audioSession.type = 'ambient' } catch { }
    ac = new (window.AudioContext || window.webkitAudioContext)();
    for (const n of ['tap', 'tick', 'stash', 'done', 'all-done', 'fail']) fetch(`assets/sounds/${n}.wav`).then(r => r.arrayBuffer()).then(b => ac.decodeAudioData(b)).then(b => { clips[n] = b }).catch(() => { });
  }
  if (ac.state !== 'running') ac.resume().catch(() => { });
}
function play(name) {
  if (!on() || document.hidden || ac?.state !== 'running' || !clips[name]) return;
  const s = ac.createBufferSource(); s.buffer = clips[name]; s.connect(ac.destination); s.start();
}
export const sound = sounder(play);
/** `tap` for a press, `tick` for each tab passed on the nav bar. They never wait and never hold up the others. */
export const click = name => window.stashHost?.click ? void window.stashHost.click(name).catch(() => { }) : play(name);
/** `enabled()` says whether this host and this person want sounds at all. */
export function initSound(enabled) {
  on = enabled;
  addEventListener('pointerdown', unlock, true); addEventListener('keydown', unlock, true);
}
