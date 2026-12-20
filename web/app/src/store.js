// The queue as the host reports it, followed with changes(since, 20000) in a loop.
const jobs = new Map();
const subs = new Set();
const seen = new Map(); // id -> [{t, bytes}] for speed and time left, worked out from how fast the size grows
let rev = 0, running = false, ready = false;

export const store = {
  get ready() { return ready },
  all: () => [...jobs.values()],
  get: id => jobs.get(+id),
  top: () => [...jobs.values()].filter(j => j.parent == null),
  children: id => [...jobs.values()].filter(j => j.parent === +id).sort((a, b) => (a.index ?? 0) - (b.index ?? 0)),
  sub(fn) { subs.add(fn); return () => subs.delete(fn) },
  /** Put a job the host returned (submit, control) in at once instead of waiting for the feed. */
  put(j) { if (j && j.id != null) { note(j); jobs.set(j.id, j); emit() } else if (j && j.removed != null) { jobs.delete(+j.removed); emit() } },
  speed(id) {
    const h = seen.get(+id); if (!h || h.length < 2) return 0;
    const a = h[0], b = h[h.length - 1], dt = (b.t - a.t) / 1000;
    return dt > .5 ? Math.max(0, (b.bytes - a.bytes) / dt) : 0;
  },
  start(host) {
    if (running) return; running = true;
    (async function loop() {
      let fails = 0;
      while (running) {
        try {
          const c = await host.changes(rev, ready ? 20000 : 0);
          if (c.full) jobs.clear();
          for (const j of c.jobs || []) { note(j); jobs.set(j.id, j) }
          for (const id of c.removed || []) jobs.delete(+id);
          rev = c.rev ?? rev; ready = true; fails = 0; emit();
          // The Android bridge answers at once; give it a breath so polling never spins.
          if (host.kind === 'android') await new Promise(r => setTimeout(r, 700));
        } catch (e) {
          fails++;
          await new Promise(r => setTimeout(r, Math.min(8000, 1000 * fails)));
        }
      }
    })();
  },
  stop() { running = false },
};
function note(j) {
  const h = seen.get(j.id) || [];
  const now = performance.now();
  if (!h.length || h[h.length - 1].bytes !== j.bytes) h.push({ t: now, bytes: j.bytes || 0 });
  while (h.length > 6 || (h.length > 2 && now - h[0].t > 8000)) h.shift();
  seen.set(j.id, h);
}
let queued = false;
function emit() {
  if (queued) return; queued = true;
  requestAnimationFrame(() => { queued = false; for (const f of subs) { try { f() } catch (e) { console.error(e) } } });
}

/** Counts for the Queue badge: everything not finished. */
export const activeCount = () => store.top().filter(j => ['queued', 'running', 'paused', 'downloaded'].includes(j.state)).length;
