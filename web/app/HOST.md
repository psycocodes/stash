# stash UI host contract

The stash screens in `web/app/` (onboarding, Home, Download page, Queue, Vault, Settings) are one
static bundle used by two hosts (Rules included):

- **Web app**: served by `download serve --web web/app` and talking to the `/v1` HTTP API of the
  same process (`src/host-http.js`).
- **Android app**: loaded from the APK's assets in a WebView, talking to the in-process engine over
  a JavaScript bridge (`src/host-android.js`, Kotlin `StashBridge`).

The UI only ever calls `window.stashHost`. Every method returns a Promise. Errors reject with an
`Error` whose message is user-facing text.

| Method | Result |
| --- | --- |
| `kind` | `"web"` or `"android"` (a plain property) |
| `info()` | `{app:"stash", version, folder}`: `folder` is the base folder's display name |
| `submit({url \| text, mode?, max_height?, folder?, playlist?})` | `{job, jobs, skipped:[{url, reason}]}`: `text` may hold several links, `reason` is an `error_code` word |
| `links(text)` | `{links:[{url, site}], options}`: what a paste would stash. No network |
| `probe(url)` | `{title, site, thumbnail, duration, kind, count}` for the preview |
| `route(url, type?)` | `{folder, id, rule}`, `folder` null for the base folder |
| `rules()` | `{rules:[{id, folder, host, type, origin, conflict?}]}` in the order they win |
| `restoreFolder()` | tree, with the last removed folder back |
| `control(id, action)` | the job, or `{removed:id}`; action is pause, resume, retry, cancel, remove, now, stop |
| `changes(since, waitMs)` | `{rev, full, jobs:[job], removed:[id]}`; `full` replaces the list |
| `vault(path)` | `{path, folders:[{name,path,items,size,id?,rule?,colour?}], files:[{name,path,ext,type?,size,modified}]}` |
| `open(path)` | opens a Vault file with the device's default app (web: downloads it) |
| `folders()` | `{next_id, folders:[{id,parent,name,order,rule?,no_rule?,conflict?,colour?}]}` |
| `createFolder({name, parent?, rule?, colour?})` | `{id, tree}` |
| `editFolder(id, {name?, rule?, colour?, move?, take?})` | tree |
| `removeFolder(id, keepContents)` | `{removed, tree}` |
| `prefs()` / `setPrefs(options)` | engine options `{mode, max_height, compat, subtitles, playlist}` |
| `clipboard()` | text on the clipboard, or `""` when the platform does not allow reading it |
| `permission(kind)` / `requestPermission(kind)` | `"granted"`, `"denied"` or `"ask"`; kind is `notifications` or `storage` |
| `chooseFolder()` | `{label}` of the newly chosen base folder, or `null` (web: always `null`) |
| `settings()` / `setSettings(obj)` | client settings, listed under [Settings keys](#settings-keys). The answer is the whole stored object |
| `thumb({path} \| {job})` | a small cached picture the page can show (a `blob:`, `data:` or app-served URL, never a remote one), or `null` |

The web host has three more, used only by its pairing screen: `paired()`, `pair(token)` and
`unpair()`. The token is kept in `localStorage` (`stash.token`); a 401 from the host fires a
`stash:unpaired` event on `window` and the UI shows the pairing screen again.

## The Android bridge

The page picks the Android host when `window.StashNative` exists. Each call is

```js
window.StashNative.call(callId, method, argsJson)
```

`callId` is a number, unique per call; `method` is a name from the table above; `argsJson` is a
JSON array of the method's arguments in order (`"[]"` for none, `"[42,\"pause\"]"` for
`control(42, "pause")`). The native side answers later, on the UI thread, with

```js
window.__stashResolve(callId, ok, payload)
```

where `ok` is a boolean and `payload` is the result as JSON text (or, when `ok` is false, the user-facing
error text). The page defines `window.__stashBack()`; the native side calls it on the system Back
gesture and it returns `true` if the page handled it (closed a sheet, left a folder or the Download
page) and `false` when the app should go to the background.

A rule is `{host?, type?, origin:"inferred"|"explicit"}`. A rule choice sent to the host is
`{kind:"auto"}`, `{kind:"none"}` or `{kind:"set", site?, type?}`.

A job is `{id, kind, state, url, title, site, progress, bytes, live, files, error, options, parent,
index, created, updated, folder, priority, paths, items?, stage?, thumbnail?, error_code?, attempts?, missing_subtitles?}`. `state` is queued, running, paused,
downloaded, done, failed or canceled. `paths` are the saved files below the base folder. The new fields are
the ones in the shared data contract of [docs/BUILD-REQUIREMENTS.md](../../docs/BUILD-REQUIREMENTS.md);
`items` is `{total, saved, failed}` on a playlist.

## Settings keys

`setSettings` must keep every key, or the switch resets when the app reopens.

| Key | Type, default | Who acts on it |
| --- | --- | --- |
| `atOnce` | 1 to 8, 3 | Android queue |
| `wifiOnly`, `background` | bool, false and true | Android queue |
| `tabBar` | `"island"` or `"flush"`, `"island"` | page |
| `onboarded` | bool, false | both |
| `less` | bool, false | page (no motion) |
| `sounds` | bool, true | web: page. Android: the host, see below |
| `haptics` | bool, true | Android host |
| `nprog`, `ndone`, `nfail` | bool, true | Android: post the progress, finished and failed notifications |
| `saves` | number, 0 | page (counts finished downloads for the coffee card) |
| `coffeeNo` | bool, false | page ("Not now") |

## What only the Android app can do

The page hides or falls back when a method is missing, so each one is added to `StashBridge` **and** to
`METHODS` in `src/host-android.js` together.

| Method | Behaviour | Without it |
| --- | --- | --- |
| `shareFile(path)` | Android share sheet with the saved file at `path` (below the base folder), as a content URI with read access. Reject when the file is gone | "Share" shares or copies the link |
| `openSystem(kind)` | `"battery"`: the battery settings for stash. `"notifications"`: the app's notification settings | the Battery and "Android notification settings" rows are hidden |

`compose(kind, body)` for "Send a report" is not called yet: the destination is undecided (`REPORT_TO` in
`src/logic.js` is empty, so nothing about reports is shown). The coffee card is likewise hidden while
`TIP_URL` there is empty.

The host also owes, with no method:

- **Sounds.** The page is silent when `kind` is `"android"`. The app plays `assets/sounds/*.wav` itself and
  sets its two notification channels, as in [docs/UX-GUIDE.md](../../docs/UX-GUIDE.md) section 6, and stays
  quiet when `sounds` is false.
- **Haptics.** One small tick when a download finishes, when `haptics` is true. The page calls
  `navigator.vibrate(12)` when a Vault hold menu opens, which needs the `VIBRATE` permission.
- **Insets.** The page has `<meta name="stash-insets" content="css">`: draw it edge to edge and set
  `--safe-top`, `--safe-right`, `--safe-bottom`, `--safe-left` and `--safe-keyboard` on `<html>`, in CSS
  px, again after every change. Use `#0e0e0e` behind the WebView.
- **Keyboard.** Set `IME_FLAG_NO_EXTRACT_UI` on the WebView's input connection, so the landscape keyboard
  does not cover Home with a full-screen editor.
- **Back.** `window.__stashBack()` as above; it also closes the page's own dialogs.
- **Thumbnails.** `thumb` returns `null` in `host-android.js` today: marbles, tickets and Vault tiles stay
  plain until the host returns a local picture.

`web/dev/fake-host.js`, outside the shipped bundle, implements the whole contract for developing the page
in a browser.

Media processing never leaves a device the user owns: the web app only talks to the user's own
`download serve`, never to a third-party server.
