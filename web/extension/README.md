# stash browser extension

Sends the page, a link or the selected links to stash on this computer, from the toolbar button and
the right-click menu. Chromium and Firefox, Manifest V3, one source folder. The design is
[UX-GUIDE section 5](../../docs/UX-GUIDE.md#5-browser-extension-n8).

## Build

```
node web/extension/build.mjs <outDir>     # keep outDir outside the repo
node --test web/extension                 # the rules about links and answers
```

Needs Node 22+ and the `zip` command. It writes, in `outDir`:

- `stash-extension-chromium/` and `stash-extension-chromium-<version>.zip`
- `stash-extension-firefox/` and `stash-extension-firefox-<version>.zip`
- `stash-web-<version>.zip` (the web app in `web/app`, without notes)

The version comes from `versionName` in `app/build.gradle.kts`.

## Load it

- **Chromium:** `chrome://extensions`, turn on Developer mode, Load unpacked, pick `stash-extension-chromium/`.
- **Firefox 115+:** `about:debugging#/runtime/this-firefox`, Load Temporary Add-on, pick
  `stash-extension-firefox/manifest.json`. It is gone after a restart; keeping it needs a signed add-on.

## Pair

1. Run `download serve --pair` on this computer. It prints a token once.
2. Open the extension's options, paste the token, press Connect. Change the address only if you gave
   `serve` another `--listen` port.

The extension reaches only `download serve`. With only the desktop app running it says stash is not running.

## Permissions

| Permission | What it is for |
| --- | --- |
| `http://127.0.0.1/*`, `http://localhost/*` | Calling `download serve`. The host sends no CORS headers, so the browser needs these. Both names, because the options accept either. No other host is asked for |
| `activeTab` | The address and title of the tab, and its selection, only when you open the popup or use the menu |
| `scripting` | Reading the real addresses behind the selected words, in that tab, at that moment |
| `contextMenus` | `stash link`, `stash selected links`, `stash page` |
| `storage` | The address and token (`storage.local`), and the last failed menu send until a popup shows it (`storage.session`) |

The token is kept in the extension's storage and sent only as a Bearer header to `127.0.0.1` or
`localhost`. It never goes into a web page, a URL or a log.

## Known limits

- **Folder names are missing until the host is fixed.** A browser sends an extension's GET without an
  `Origin` header, and `serve.rs` takes that for a web page (403). So "Goes to …" is left out and the
  options say only "Connected." Stashing is not affected.
- In selected text, an address counts when it starts with `http://`, `https://`, `ftp://`, `magnet:`,
  `www.` or `youtu.be/`. Links behind words always count. Where a page does not let the extension
  look (the built-in PDF viewer, for one), the menu sends the selected text as it is.
- The host takes at most 64 KiB a request, several hundred links.
