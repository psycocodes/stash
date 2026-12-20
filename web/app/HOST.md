# stash UI host contract

The stash screens in `web/app/` (onboarding, Home, Download page, Queue, Vault, Settings) are one
static bundle used by two hosts:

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
| `submit({url, mode?, max_height?, folder?})` | the new job (shape below) |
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
| `settings()` / `setSettings(obj)` | client settings: `{atOnce, wifiOnly, background, tabBar:"island"|"flush", onboarded}` |

A rule is `{host?, type?, origin:"inferred"|"explicit"}`. A rule choice sent to the host is
`{kind:"auto"}`, `{kind:"none"}` or `{kind:"set", site?, type?}`.

A job is `{id, kind, state, url, title, site, progress, bytes, live, files, error, options, parent,
index, created, updated, folder, priority, paths, items?}`. `state` is queued, running, paused,
downloaded, done, failed or canceled. `paths` are the saved files below the base folder.

Media processing never leaves a device the user owns: the web app only talks to the user's own
`download serve`, never to a third-party server.
