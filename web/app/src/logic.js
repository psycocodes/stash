// Rules the screens share that need no page: layout classes (docs/UX-GUIDE.md 1), the Home bar (2), nav drag
// maths (3), sounds (6), failure words (7), playlist rows and the messages for finished downloads.
// Tested by web/test/logic.test.mjs.
const clamp = (v, a = 0, b = 1) => Math.max(a, Math.min(b, v));

/** First match wins. `rail` is the side rail, else the bottom bar. H is measured without the keyboard. */
export function layoutOf(W, H) {
  const cls = W > H && W >= 600 && H < 520 ? 'short' : W < 600 ? 'phone' : W < 840 ? 'medium' : 'wide';
  return { cls, rail: cls === 'short' || cls === 'wide' || (cls === 'medium' && W > H) };
}
/** The width left for a page: the rail takes 8 + 56 + 8, plus the left safe inset. */
export const contentWidth = (W, rail, inset = 0) => rail ? W - 72 - inset : W;

export const goLabel = n => n >= 2 ? `stash ${n} links` : 'stash';
export function videoInList(url) {
  try { const u = new URL(url); return /(^|\.)youtube\.com$/.test(u.hostname) && u.searchParams.has('v') && u.searchParams.has('list') } catch { return false }
}
export const shortLink = url => String(url).replace(/^https?:\/\/(www\.)?/i, '');

/* ---- nav drag: one number, the finger's place in tabs, drives everything ---- */
export const approach = (v, target, rate, dt) => v + (target - v) * (1 - Math.exp(-rate * dt));
/** Where the finger is, in tabs 0..count-1. `start` is the bar's leading edge, `step` one tab. */
export const tabAt = (x, start, step, count = 4) => clamp((x - start) / step - .5, 0, count - 1);
/** The pill's size: it stretches along the bar and thins with speed (tabs a second), and squashes on press. */
export function pillShape(speed, press) {
  const s = clamp(speed / 12), sq = 1 - .14 * press;
  return { along: sq * (1 + .42 * s), across: sq * (1 - .16 * s) };
}

/* ---- failures ---- */
export const ERRORS = {
  refused: ['The site refused it', 'The site refused the download. This often passes. Try again in a few minutes.', 'retry'],
  bot_check: ['YouTube wants a sign-in check', 'YouTube asked for a sign-in check. This often passes. Try again in a few minutes.', 'retry'],
  removed: ['No longer on the site', 'This was removed from the site, or the link is wrong.', 'remove'],
  sign_in: ['Needs an account', 'The site only shows this to people who are signed in. stash cannot sign in.', 'open'],
  region: ['Not available in your country', 'The site does not show this in your country.', 'remove'],
  network: ['No connection', 'The connection dropped. What was downloaded is kept.', 'retry'],
  disk_full: ['Not enough space', 'There is not enough space left. Free some up, then try again. What was downloaded is kept.', 'retry'],
  folder_lost: ['Can\u2019t open the folder', 'stash can no longer open the folder it saves to. Choose it again to carry on.', 'folder'],
  unsupported: ['Not supported', 'stash does not support this link.', 'remove'],
  empty: ['Nothing to save in this playlist', 'Nothing to save in this playlist.', 'remove'],
  internal: ['Something went wrong', 'Something went wrong in stash.', 'retry'],
};
/** Why a waiting download was put off, or ''. */
export const putOff = j => j.state === 'queued' && j.error_code === 'bot_check' ? 'YouTube wants a sign-in check. Trying again soon' : '';
export function failure(j, web) {
  if (j.state === 'canceled') return { code: 'canceled', short: 'Canceled', long: 'You canceled it.', act: 'retry', detail: '' };
  const code = ERRORS[j.error_code] ? j.error_code : 'internal';
  let [short, long, act] = ERRORS[code];
  if (act === 'folder' && web) act = 'retry';
  return { code, short, long, act, detail: code === 'internal' ? String(j.error || '').split('\n')[0].slice(0, 120) : '' };
}

/** "Saved without English captions", or a count from three languages up. */
export function captionsNote(missing) {
  if (!missing?.length) return '';
  if (missing.length > 2) return `Saved without ${missing.length} captions`;
  let names = null;
  try { names = new Intl.DisplayNames(['en'], { type: 'language' }) } catch { }
  const name = c => { try { return names?.of(c) || c } catch { return c } };
  return `Saved without ${missing.map(name).join(' and ')} captions`;
}

/** The steps a download goes through. An audio-only one has no picture and nothing to join. */
export const STAGES = { details: 'Details', video: 'Picture', audio: 'Sound', joining: 'Joining', saving: 'Saving' };
export const stagesOf = j => j.options?.mode === 'audio' ? ['details', 'audio', 'saving'] : Object.keys(STAGES);
/** "Sound, step 3 of 5". */
export function stageText(j) {
  const name = STAGES[j.stage]; if (!name) return '';
  const all = stagesOf(j), i = all.indexOf(j.stage);
  return i < 0 ? name : `${name}, step ${i + 1} of ${all.length}`;
}

export const TIP_URL = 'https://buymeacoffee.com/gmohikshitg';
export const REPO_URL = 'https://github.com/psycocodes/stash';
// Not decided yet (BUILD-REQUIREMENTS, Decisions): while empty, nothing about it is shown.
// shortcut: no report builder or preview sheet yet, to be written together with the destination.
export const REPORT_TO = '';

/* ---- playlists: one row, its items never separate rows ---- */
export function playlistRow(j) {
  const { total = 0, saved = 0, failed = 0 } = j.items || {};
  if (j.state === 'failed') {
    if (j.error_code === 'empty' || (j.items && !total)) return { group: 'needs', line: 'Nothing to save in this playlist', act: 'remove' };
    return { group: 'needs', line: total ? `None of the ${total} could be saved` : 'It could not be read', act: 'retry' };
  }
  if (j.state === 'canceled') return { group: 'needs', line: 'Canceled', act: 'retry' };
  if (j.state === 'done') return failed ? { group: 'needs', line: `${saved} of ${total} saved, ${failed} failed`, act: 'retry' } : { group: 'done', line: `${saved} saved`, act: null };
  if (j.state === 'paused') return { group: 'now', line: 'Paused', act: 'resume' };
  if (j.state === 'queued') return { group: 'next', line: total ? `Waiting, ${total} items` : 'Waiting', act: 'now' };
  return { group: 'spot', line: total ? `${saved}/${total}` : 'Reading the playlist', act: 'pause' };
}

/** Saved with nothing left to say: a playlist with failed items is not. */
export const isSaved = j => j.state === 'done' && !j.items?.failed;
export const isStuck = j => j.state === 'failed' || (j.state === 'done' && !!j.items?.failed);

/* ---- finished and failed: one message, one sound ---- */
/** Compares with the last look. Only changes seen while the app is open count. `seen` maps id to 'live', 'saved' or 'stuck'. */
export function transitions(seen, jobs) {
  const done = [], failed = [];
  for (const j of jobs) {
    if (j.parent != null) continue;
    const now = isSaved(j) ? 'saved' : isStuck(j) ? 'stuck' : 'live', was = seen.get(j.id);
    if (was && was !== now) { if (now === 'saved') done.push(j); else if (now === 'stuck') failed.push(j) }
    seen.set(j.id, now);
  }
  return { done, failed };
}
const titleOf = j => j.title || shortLink(j.url);
/** `folder(job)` names where it went. Returns { title, sub, to } with `to` a route. */
export function messageFor(done, failed, folder, web) {
  if (failed.length > 1) return { title: `${failed.length} need you`, sub: '', to: 'queue/needs' };
  const j = failed[0] || done[0];
  if (!j) return null;
  const pl = j.kind === 'playlist';
  if (failed.length) return { title: titleOf(j), sub: pl ? playlistRow(j).line : failure(j, web).short, to: 'job/' + j.id };
  if (done.length > 1) return { title: `${done.length} saved`, sub: `${titleOf(j)} and ${done.length - 1} more`, to: 'job/' + j.id };
  return { title: titleOf(j), sub: pl ? `${j.items?.saved ?? 0} saved to ${folder(j)}` : `Saved to ${folder(j)}`, to: 'job/' + j.id };
}

/**
 * Sounds that land together are one: the first waits 300 ms, then fail beats all-done beats done, and 4 s of quiet
 * follow. all-done waits the quiet out; the rest are dropped. "stash" plays at once unless something is playing.
 */
export function sounder(play, later = setTimeout, now = Date.now) {
  let batch = null, quiet = 0, busy = 0;
  const go = name => { busy = now() + 900; play(name) };
  return name => {
    if (name === 'stash') { if (now() >= busy) go(name); return }
    if (batch) { batch.add(name); return }
    if (now() < quiet) { if (name === 'all-done') later(() => go(name), quiet - now()); return }
    batch = new Set([name]);
    later(() => {
      const s = batch.has('fail') ? 'fail' : batch.has('all-done') ? 'all-done' : 'done';
      batch = null; quiet = now() + 4000; go(s);
    }, 300);
  };
}
