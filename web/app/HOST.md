# stash UI host contract

The stash screens in `web/app/` (onboarding, Home, Download page, Queue, Vault, Settings) are one
static bundle used by two hosts (Rules included):

- **Web app**: served by `stash serve --web web/app` and talking to the `/v1` HTTP API of the
  same process (`src/host-http.js`).
- **Android app**: loaded from the APK's assets in a WebView, talking to the in-process engine over
  a JavaScript bridge (`src/host-android.js`, Kotlin `StashBridge`).

The UI only ever calls `window.stashHost`. Every method returns a Promise. Errors reject with an
`Error` whose message is user-facing text.

| Method | Result |
| --- | --- |
| `kind` | `"web"` or `"android"` (a plain property) |
| `info()` | `{app:"stash", version, folder, accent?, accentDeep?}`: `folder` is the base folder's display name; `accent` and `accentDeep` are the phone's Material colours (Android 12+), and without them the page is teal |
| `submit({url or text, mode?, max_height?, folder?, playlist?, start?, end?, stop_after?, stop_at?})` | `{job, jobs:[job], skipped:[{url, reason}]}`. `text` may hold several links, each taken once; `job` is the first new job, or `null` when every link was skipped. `reason` is an `error_code` word. `playlist:true` takes the whole playlist behind a video link. `start` and `end` (seconds) save a part of one video or audio; `stop_after` (recorded seconds) and `stop_at` (Unix seconds) end a live recording and do nothing to other links |
| `links(text)` | `{links:[{url, site}], options}`: what `submit({text})` would stash, without asking any site. `site` may be `null` |
| `probe(url)` | `{title, site, thumbnail, duration, kind, count, size}`, read from the site before stashing. `kind` is video, audio, photo, gif, file or playlist; `count` is a playlist's length; `size` is the bytes of the whole thing, so a part weighs about its share of `duration`; `thumbnail` is a `data:` URL. Unknown values are `null` |
| `route(url, type?)` | `{folder, id, rule}`: where a new download would go now (`folder: null` is the base folder), and the rule that decided |
| `rules()` | `{rules:[{id, folder, host, type, origin, conflict?}]}` in the order they win |
| `starterFolders()` | the tree, with the starter folders (YouTube, Music, Audio, Instagram, X, TikTok, Reddit) that were missing added, each with its rule |
| `restoreFolder()` | the tree with the last removed folder back; an error when there is none |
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
| `thumb({path} or {job})` | a small picture of a Vault file or of a job as a URL for an `<img>` (web: `blob:`, Android: `data:`), or `null` |

The web host has three more, used only by its pairing screen: `paired()`, `pair(token)` and
`unpair()`. The token is kept in `localStorage` (`stash.token`); a 401 from the host fires a
`stash:unpaired` event on `window` and the UI shows the pairing screen again.

## The Android bridge

The page picks the Android host when `window.StashNative` exists. Each call is

```js
window.StashNative.call(callId, method, argsJson)
```

`callId` is a number as a string, unique per call; `method` is a name from the table above; `argsJson` is a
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
`{kind:"auto"}`, `{kind:"none"}` or `{kind:"set", site?, type?}`. A new or changed rule only affects
new downloads: it never moves saved files or changes where a waiting job goes.

A job is `{id, kind, state, url, title, site, progress, bytes, live, files, error, error_code, attempts,
stage, thumbnail, missing_subtitles, options, parent, index, created, updated, folder, priority, paths,
items?}`. `state` is queued, running, paused, downloaded, done, failed or canceled. `paths` are the saved
files below the base folder.

A job's `options` are the ones it was sent with. `options.start` and `options.end` (seconds) are the chosen part;
either is `null` or absent when not chosen: no `start` is the beginning, no `end` is the end.

- `stage` is what a running or downloaded job is doing: details, video, audio, joining or saving. It is
  `null` otherwise, and never goes back within one attempt.
- `error_code` comes and goes with `error`: refused, removed, sign_in, region, network, disk_full,
  folder_lost, unsupported, empty or internal. `attempts` counts the tries that failed so far.
- `thumbnail` is the site's own picture address. Show it through `thumb({job})`: the Android page may
  not load anything from the network.
- `missing_subtitles` are the languages asked for that the site did not give.
- A playlist (`kind: "playlist"`) has `items: {total, saved, failed}` and follows its items: running
  while any runs, queued while the rest wait, paused when only paused ones are left, then done. Done
  with `items.failed` above 0 means partly saved; failed means nothing was saved. Pause, resume and
  cancel act on every unfinished item, retry on the failed ones only, and remove takes the items off
  the list but leaves saved files alone.

## Settings keys

`setSettings` must keep every key, or the switch resets when the app reopens. The Android app keeps
keys it does not know, and adds a read-only `maxAtOnce`: the most downloads it runs at once.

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
| `click(name)` | Plays the short `tap` or `tick` sound when Sounds is on. Answers `null` | Not there: the page plays them itself |
| `openSystem(kind)` | `"battery"`: the battery settings for stash. `"notifications"`: the app's notification settings | the Battery and "Android notification settings" rows are hidden |

`compose(kind, body)` for "Send a report" is not called yet: the destination is undecided (`REPORT_TO` in
`src/logic.js` is empty, so nothing about reports is shown). The coffee card is likewise hidden while
`TIP_URL` there is empty. The Android app already has `compose`: a draft in the person's mail app, subject
`stash <kind>`, with no recipient; it rejects when there is no mail app.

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

`web/dev/fake-host.js`, outside the shipped bundle, implements the whole contract for developing the page
in a browser.

Media processing never leaves a device the user owns: the web app only talks to the user's own
`stash serve`, never to a third-party server.
