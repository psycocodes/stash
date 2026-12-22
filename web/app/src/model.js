// What the screens show for an engine job: words, numbers and the small folder icon.
import { esc, size, fmtT, site, marble } from './util.js';
import { store } from './store.js';

export const ST = { queued: 'wait', running: 'run', paused: 'paused', downloaded: 'saving', done: 'done', failed: 'fail', canceled: 'canceled' };
export function vm(j) {
  const s = site(j.url), n = j.kind === 'playlist' && j.items?.total ? j.items : null;
  // A playlist's bar counts items, saved or not; anything else follows its bytes.
  const p = n ? ((n.saved || 0) + (n.failed || 0)) / n.total : j.state === 'done' || j.state === 'downloaded' ? 1 : (j.progress ?? 0);
  const sp = j.state === 'running' ? store.speed(j.id) : 0, total = j.progress > 0 ? j.bytes / j.progress : 0;
  const o = j.options || {}, audio = o.mode === 'audio';
  return {
    j, id: j.id, st: ST[j.state] || 'wait', live: !!j.live, pl: j.kind === 'playlist', pri: !!j.priority,
    t: j.title || s || j.url, site: s || String(j.site || '').toLowerCase(), url: j.url, p, bytes: j.bytes || 0, sp, total,
    left: sp > 0 && total > j.bytes ? (total - j.bytes) / sp : null,
    fold: folderName(j), bg: marble(j.url), fmt: audio ? (o.compat ? 'Audio · M4A' : 'Audio') : (o.max_height ? o.max_height + 'p' : 'Best'),
    secs: j.live ? Math.max(0, (j.state === 'running' ? Date.now() / 1000 : (j.updated || 0)) - (j.created || 0)) : 0, items: j.items || null,
  };
}
export function folderName(j) {
  if (j.folder) return String(j.folder).split('/').filter(Boolean).pop() || 'Vault';
  const p = (j.paths || [])[0];
  if (p && p.includes('/')) return p.split('/').slice(-2, -1)[0];
  return 'Vault';
}
export function folderPath(j) {
  const p = (j.paths || [])[0];
  return p && p.includes('/') ? p.split('/').slice(0, -1).join('/') : (j.folder || '');
}
export const speedText = b => b > 0 ? (b / 1e6).toFixed(1) + ' MB/s' : '—';
export const agoText = s => { const m = Math.round((Date.now() / 1000 - s) / 60); return m < 1 ? 'just now' : m < 60 ? m + ' min ago' : m < 1440 ? Math.round(m / 60) + ' h ago' : Math.round(m / 1440) + ' d ago' };
export const today = s => new Date(s * 1000).toDateString() === new Date().toDateString();

/** The Outline folder icon shared by the Queue, the Vault and the download page (artifact "mf-line"). */
export function miniFolder(w = 16, t = '#9a9aa6') {
  const h = Math.round(w * .875);
  return `<span class="mf mf-line"><svg width="${w}" height="${h}" viewBox="0 0 32 28" aria-hidden="true"><path d="M3 7 Q3 4 6 4 H11.5 Q13 4 14 5.4 L15 7 H26 Q29 7 29 10 V23 H3 Z" fill="none" stroke="${t}" stroke-width="1.7" stroke-linejoin="round"/><path d="M2.2 12.4 Q2.2 10.6 4 10.6 H28 Q29.8 10.6 29.8 12.4 L28.9 24.2 Q28.7 26 26.9 26 H5.1 Q3.3 26 3.1 24.2 Z" fill="#111" stroke="${t}" stroke-width="1.7" stroke-linejoin="round"/></svg></span>`;
}
export { esc, size, fmtT };

/* The job's own picture, asked for once. The Android page cannot load the site's address itself, so the host serves it. */
const pics = new Map();
export function pictureOf(j, host, then) {
  if (!j.thumbnail) return '';
  let u = pics.get(j.id);
  if (u === undefined) { u = Promise.resolve(host.thumb?.({ job: j.id })).then(v => { pics.set(j.id, v || ''); return v }).catch(() => { pics.set(j.id, '') }); pics.set(j.id, u) }
  if (typeof u === 'string') return u;
  u.then(v => v && then?.()); // everyone who asked while it was loading is told, not only the first
  return '';
}
/** JSON quoting is also CSS string quoting, so an odd address cannot break out of url(). */
export const paintPic = (el, url, fallback) => { const v = url ? `url(${JSON.stringify(url)}) center/cover` : fallback; if (el._bg !== v) { el._bg = v; el.style.background = v } };
