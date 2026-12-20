# stash browser extension

Chromium and Firefox, Manifest V3. One source folder; `build.mjs` writes the two manifests and the zips.

```
node web/extension/build.mjs /path/to/outdir
```

It writes `stash-extension-chromium-<version>.zip`, `stash-extension-firefox-<version>.zip` and
`stash-web-<version>.zip` (the web app in `web/app`, without notes). The version comes from
`versionName` in `app/build.gradle.kts`. It needs Node 18+ and the `zip` command.

## How it reaches stash

Route: **localhost HTTP**. The extension talks only to `download serve` on the same computer, at
`http://127.0.0.1:8765` unless the options page says another local port. Every request carries the
pairing token from `download serve --pair` as a Bearer token. The host refuses web pages but lets
extension origins (`chrome-extension://`, `moz-extension://`) in, and still checks the token.

No native messaging: it would need a host manifest installed per browser and per OS, and the CLI
already serves the same API the web app uses. The extension asks for no other hosts:
`host_permissions` are `http://127.0.0.1/*` and `http://localhost/*` only, and the options page
refuses any host that is not one of those two.

Permissions: `activeTab` (the popup reads the current tab's link when you open it), `contextMenus`
("Stash link" on a right-clicked link) and `storage` (the host and token, kept in
`storage.local`). Firefox grants host permissions at run time, so Save in the options asks for them.

## What it does

- **Popup** (the share sheet's look): the current tab as one folder-tab card. While it checks, a
  pulsing skeleton with a ball placeholder; then the card with its ball, the format row
  Default / Best / Smallest / Audio, "Saves to <folder>" and a Stash button (Stash, Stash best,
  Stash smallest, Stash audio). A link it can't take shows "Can't stash this link", why, the link and
  Close. If stash isn't running or the extension isn't paired, it says so with Set up stash.
- **Context menu**: "Stash link" on any link sends it straight away; the toolbar badge shows ✓ or !.
- **Options**: host and token, with Save and test (it calls `/v1/info`).

Format mapping: Default sends the link alone (stash's own preferences apply); Best is video at the
best height; Smallest is video at 360p; Audio is audio only.

## Load it unpacked

Build, unzip the Chromium zip and load the folder in `chrome://extensions` (Developer mode), or open
`about:debugging` in Firefox and load the Firefox zip as a temporary add-on.
