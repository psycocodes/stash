// Everything that talks to `download serve` on this computer (localhost HTTP, token from
// `download serve --pair`), and the small rules about links and answers. Nothing here talks to any other server.
const api = globalThis.browser || globalThis.chrome;
export const DEFAULT_HOST = 'http://127.0.0.1:8765';

/** The address as an origin when it is on this computer, else null: the token goes nowhere else. */
export function localOrigin(address) {
  try {
    const u = new URL(address);
    return u.protocol === 'http:' && (u.hostname === '127.0.0.1' || u.hostname === 'localhost') ? u.origin : null;
  } catch { return null }
}

export async function config() {
  const c = await api.storage.local.get(['host', 'token']);
  return { host: c.host || DEFAULT_HOST, token: c.token || '' };
}

/** A failure the screens can tell apart: unpaired, down, token, refused or error. */
const fail = (state, message) => Object.assign(new Error(message || state), { state });

async function call(path, body) {
  const { host, token } = await config();
  const origin = localOrigin(host);
  if (!token || !origin) throw fail('unpaired');
  let r, answer = {};
  try {
    r = await fetch(origin + '/v1' + path, {
      method: body ? 'POST' : 'GET',
      headers: { Authorization: 'Bearer ' + token, ...(body && { 'Content-Type': 'application/json' }) },
      body: body && JSON.stringify(body),
      redirect: 'error',
      signal: AbortSignal.timeout(10000),
    });
  } catch { throw fail('down') }
  try { answer = await r.json() } catch { }
  if (r.ok) return answer;
  throw Object.assign(fail(r.status === 401 ? 'token' : r.status === 400 ? 'refused' : 'error', answer.error || `stash answered ${r.status}`), { status: r.status });
}

// The host refuses a GET that comes without an Origin header, which is how Chromium sends an extension's
// (web/extension/README.md). Those answers only name folders, so without them the screens say less.
const read = path => call(path).catch(e => { if (e.status === 403) return null; throw e });

/** Throws unless the host is running and takes the token; answers the base folder's name, or ''. */
export async function connect() {
  // A POST, so the host sees who calls. It only reads an empty text: nothing is queued.
  await call('/links', { text: '' });
  return (await read('/info'))?.folder || '';
}
/** Where a new download of `url` would go; `folder` is null for the base folder. */
export const route = (url, type) => read('/route?' + new URLSearchParams({ url, ...(type && { type }) }));

const FORMATS = { default: {}, best: { mode: 'video', max_height: 'best' }, smallest: { mode: 'video', max_height: 360 }, audio: { mode: 'audio' } };

export function isVideoInPlaylist(url) {
  try {
    const u = new URL(url);
    return /(^|\.)youtube\.com$/.test(u.hostname) && u.searchParams.has('v') && u.searchParams.has('list');
  } catch { return false }
}

/** The body of a submit. `target` is {links: [..]} or {text}. A single video in a playlist gets just the video. */
export function submitBody({ target, format = 'default', playlist = false }) {
  const { links, text } = target;
  const one = links?.length === 1 ? links[0] : null;
  return {
    ...(one ? { url: one } : { text: links ? links.join('\n') : text }),
    ...FORMATS[format],
    ...(one && isVideoInPlaylist(one) && { playlist }),
  };
}

/** The host's answer to a submit, as what a screen shows. */
export function answerState({ jobs = [], skipped = [] }) {
  return jobs.length ? { state: 'sent', count: jobs.length, skipped } : { state: 'refused', skipped };
}

export async function send(request) {
  try { return answerState(await call('/downloads', submitBody(request))) }
  catch (e) {
    if (!e.state) throw e;
    return { state: /^No link found/.test(e.message) ? 'nolink' : e.state, message: e.message, skipped: [] };
  }
}

/** The row lines of UX-GUIDE section 7. A code we do not know counts as `internal`. */
const ROW = {
  refused: 'The site refused it', removed: 'No longer on the site', sign_in: 'Needs an account', region: 'Not available in your country',
  network: 'No connection', disk_full: 'Not enough space', folder_lost: "Can't open the folder", unsupported: 'Not supported',
  empty: 'Nothing to save in this playlist', internal: 'Something went wrong',
};
export const rowLine = reason => ROW[reason] || ROW.internal;

/**
 * The links of a selection, once each. `anchors` are the real addresses behind the selected words; `text`
 * is the selected words, where an address written out counts too. Script, mail and in-page links are not
 * downloads. Anything else stash cannot use (ftp:, magnet:) is left in for the host to name as skipped.
 */
export function linksFrom({ anchors = [], text = '' }, pageUrl = '') {
  const page = pageUrl.split('#')[0];
  const found = anchors.map(a => a.href).filter(h => /^(https?|ftp|magnet):/i.test(h) && !(h.includes('#') && h.split('#')[0] === page));
  for (let [w] of text.matchAll(/(?:\b(?:https?|ftp):\/\/|\bmagnet:|\bwww\.|\byoutu\.be\/)[^\s<>"'`]+/gi)) {
    w = w.replace(/[.,;:!?)\]}…]+$/, '');
    // Link text that is (part of) an address, often cut short, is that link again, not another one.
    if (anchors.some(a => a.text?.includes(w))) continue;
    if (!/^[a-z]+:/i.test(w)) w = 'https://' + w;
    try { found.push(new URL(w).href) } catch { }
  }
  return [...new Set(found)];
}

/** Runs inside the page (scripting.executeScript), so it can use nothing from outside itself. */
export function readSelection() {
  const s = getSelection(), anchors = [];
  for (let i = 0; i < s.rangeCount; i++) {
    const range = s.getRangeAt(i);
    for (const a of document.querySelectorAll('a[href], area[href]')) {
      const r = document.createRange();
      r.selectNodeContents(a);
      // Some of the link is selected, not only touching its edge.
      if (range.compareBoundaryPoints(Range.END_TO_START, r) < 0 && range.compareBoundaryPoints(Range.START_TO_END, r) > 0)
        anchors.push({ href: String(a.href), text: a.textContent.trim() });
    }
  }
  return { anchors, text: s.toString() };
}

/** The selected links of a tab (or one frame of it), or null when the page does not let us look. */
export async function selection(tabId, frameId) {
  try {
    const [{ result }] = await api.scripting.executeScript({ target: { tabId, ...(frameId && { frameIds: [frameId] }) }, func: readSelection });
    return result;
  } catch { return null }
}
