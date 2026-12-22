// window.stashHost inside the Android app's WebView. Kotlin exposes `StashNative.call(callId, method, argsJson)`
// (argsJson: a JSON array of the method's arguments) and answers later by evaluating
// `window.__stashResolve(callId, ok, payload)`: payload is JSON text when ok, else a user-facing error message.
const pending = new Map();
let seq = 0;

window.__stashResolve = (id, ok, payload) => {
  const p = pending.get(String(id));
  if (!p) return;
  pending.delete(String(id));
  if (!ok) { p.reject(new Error(payload || 'Something went wrong')); return }
  let v = null;
  if (payload != null && payload !== '') { try { v = typeof payload == 'string' ? JSON.parse(payload) : payload } catch { v = payload } }
  p.resolve(v);
};

function call(method, ...args) {
  return new Promise((resolve, reject) => {
    const id = ++seq;
    pending.set(String(id), { resolve, reject });
    try { window.StashNative.call(String(id), method, JSON.stringify(args)) }
    catch (e) { pending.delete(String(id)); reject(new Error('stash could not reach the app')) }
  });
}

const METHODS = ['info', 'submit', 'links', 'probe', 'route', 'rules', 'restoreFolder', 'starterFolders', 'thumb', 'control', 'changes', 'vault', 'open', 'folders', 'createFolder', 'editFolder', 'removeFolder',
  'prefs', 'setPrefs', 'clipboard', 'permission', 'requestPermission', 'chooseFolder', 'settings', 'setSettings', 'shareFile', 'openSystem', 'sheet', 'click'];

export function androidHost() {
  const host = { kind: 'android', paired: () => true };
  for (const m of METHODS) host[m] = (...a) => call(m, ...a);
  return host;
}
