# Stash desktop: screens, states and setup

The desktop app lives in `rust/desktop` (crate `download-desktop`, binary `stash`). It is a
GPUI window that runs the shared Rust engine in-process: a background runner thread drives
downloads, and the window polls `Engine::changes_since` so rendering and queue controls stay
responsive. Final visual polish waits for the Android design decisions; where the Android
branch already decided something (dark monochrome, Geist, folder-tab card, halftone, red only
for live and failures), the desktop follows it.

Status words below: **Built** works in this branch and was exercised on Linux. **Partial**
works but is missing something named. **Proposed** is not built.

## Screens

The window has a left rail (logo, then icon-only tabs with a soft active pill and a red
Queue badge) and one page at a time. Tabs: **Stash / Queue / Vault / Settings**.

### Stash (Built)

| State | What shows | Data needed |
| --- | --- | --- |
| Empty | Link box with caret and placeholder "Paste a link, or drop a file here", round paste button | none |
| Typing / pasted | Link text with a movable caret; long links clip at the box and follow the caret | input text |
| Looking | Folder-tab card with the halftone field, "site · looking…", button **Stash link** | `Engine::preview` running |
| Ready, single item | Card with the thumbnail revealed by the halftone wipe (about 480 ms, top-left to bottom-right), site badge, mono number (Length or Formats) ticking to its final value, title, Video/Audio pills, button **Stash video / Stash audio / Stash file** | `MediaInfo` title, uploader, duration, formats, thumbnail |
| Ready, playlist | Same card, number is the item count, button **Stash 40 videos / Stash 12 tracks** | `PlaylistInfo` entries |
| Several links | Button **Stash 3 links** | parsed links |
| Probe failed | Card with the error line, button **Stash anyway** | probe error |
| Submitted | Toast "Added to the queue", link box clears | `Engine::submit` |
| Recent | Last finished items under the card | Done jobs |

Reduced motion (Settings → Look → Motion → Reduced) skips the wipe and the number tick.

### Queue (Built)

| State | What shows | Data needed |
| --- | --- | --- |
| Spotlight | The active job on the folder-tab card: halftone field, mono progress number, fine 1.5 px progress line | running job, bytes, progress |
| Live | Partial: the card can show a red dot and red line, but the engine does not yet mark a job as live, so it is not switched on | a live flag on the job |
| Groups | **Now / Needs you / Up next / Done** with counts | job states |
| Rows | Extension tile, title, "site · state · size"; finished rows show the saved size read from disk once | job, results on disk |
| Controls | Per row, by state: Pause and Cancel (running or queued), Resume and Cancel (paused), Retry and Remove (failed or cancelled), Open, Show and Remove (done); **Clear finished** | `Engine::control`, `clear_finished` |
| Missing subtitles | Row meta adds "no subtitles for …" | `missing_subtitles` |
| Empty | Genuine empty state | none |

### Vault (Built)

Lists the real output folder: sub-folders first, then files as small sleeve tiles with the
extension and size. Dotfiles and `.dlpart` partials are hidden. Clicking a file opens it with
the system app; **Open folder** opens the folder. Glass folders with stickers are **Proposed**
(see open questions).

### Settings (Built)

Groups: **Saving** (Save to, Change via the system folder picker, Open), **Defaults** (Format,
Quality, Subtitles, Files: Original or H.264 + AAC), **Downloads** (At the same time, 1 to 6),
**Look** (Motion: Full / Reduced), **About** (app and engine versions, site entries).
Settings search is **Proposed**.

## Input

- **Clipboard (Built):** on window focus the app reads the clipboard and offers a link it has
  not seen; Ctrl+V (Cmd+V on macOS) or the paste button inserts at the caret.
- **Drop (Built):** dropping files anywhere copies them byte for byte into the output folder,
  de-duplicates names and records them in history.
- **Link box keys (Built):** Left, Right, Home, End, Backspace, Delete, Enter stashes, Escape
  clears. Text selection and IME composition are **Partial**: not built yet (needs GPUI's
  `EntityInputHandler`).

## Windows, menus and system

| Item | Status |
| --- | --- |
| One window, 1120×760, minimum 720×520, single instance through a data-folder lock; a second start shows a startup error in the window | Built |
| Quit stops downloads cleanly; running downloads resume on next start, live recordings keep what they have | Built |
| Completion notification (title, "Saved" or the error) | Built, checked on Linux over D-Bus |
| Keyboard: Ctrl+1..4 tabs, Ctrl+V paste, Ctrl+Q quit (Cmd on macOS) | Built |
| Tray or menu-bar icon, app menu | Proposed |
| Destination picker: system folder dialog in Settings | Built. Per-item **Customize → Saving → Folder** with relative paths is Proposed |
| In-app Viewer with **Open in…** | Proposed. Files open in the system app today |
| Errors: toast for submit, control, open and import failures; failed rows sit in Needs you with the error | Built |

## Accessibility inventory

- The rail tabs and the paste button carry accessible names, roles and their shortcuts
  (GPUI 0.3 AccessKit: `aria_label`, `role`, `aria_keyshortcuts`). Not yet checked with a
  screen reader.
- Other buttons are text pills, so their text is their name. Row controls and Vault tiles do
  not have roles set yet.
- Tab focus traversal between controls is not built; keyboard use relies on the shortcuts.
- The system reduced-motion setting is not read (GPUI does not expose it), so the in-app
  Motion setting stands in for it.
- Text contrast: #F2F2F0 on #111111 and #181818; secondary text is lighter grey on the same.

## Open design questions

These wait for the Android decisions and are not invented here:

1. **Spotlight policy** when several jobs run at once (one job, rotating, or stacked).
2. **Do it now** bolt needs a priority field in the engine scheduler; not shown on desktop.
3. **Dot rings** for progress: Android has not settled the look; desktop uses the fine line.
4. **Frosted glass folders** with die-cut stickers in Vault: GPUI has no backdrop blur, so
   this needs a drawn approximation once the Android folder body is final.
5. **Halftone wipe** is drawn inverted (surface-coloured dots shrink away over the picture)
   because GPUI has no masks. It reads the same; the exact dot spread can be tuned.
6. **Per-job thumbnails** in Queue rows need the engine to keep the thumbnail URL on the job.
7. The preview card repeats the site in the badge and source line, and the button text in
   the meta line; trim once the Android share card copy is final.

## Build and run

Rust with edition 2024. Rust 1.97 fails to build `gpui-macros` 0.3.0 (it uses an unstable
`trim_prefix`); Rust 1.100.1 builds it. GPUI is pinned exactly: `gpui = "=0.3.0"`,
`gpui_platform = "=0.3.0"` (features `wayland`, `x11`, `font-kit`).

```sh
cd rust
cargo build -p download-desktop --release
./target/release/stash
```

`STASH_DATA` overrides the data folder. The default output folder is `~/Downloads/Stash`,
created on first use. FFmpeg on `PATH` is needed only for the H.264 + AAC files setting.

### Linux (Wayland and X11)

Ubuntu/Debian packages used for this build:

```sh
sudo apt install pkg-config clang libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libx11-xcb-dev libxcb1-dev libvulkan-dev mesa-vulkan-drivers libfontconfig-dev \
  libfreetype-dev libssl-dev libzstd-dev
```

Rendering uses Vulkan (wgpu). Notifications go over the XDG notifications D-Bus interface,
so a notification daemon must be running to see them.

### Windows

MSVC toolchain (Visual Studio Build Tools with the C++ workload and Windows SDK). GPUI uses
its Direct3D 11 renderer. **Not built or tested here:** no Windows runner was available.

### macOS

Xcode command line tools. Text uses the `font-kit` feature; rendering uses Metal.
**Not built or tested here:** no macOS runner was available.

### Licence

The bundled Geist and Geist Mono fonts are under the SIL Open Font License 1.1
(`rust/desktop/assets/fonts/OFL.txt`). GPUI is Apache-2.0.

## Verified on Linux (December 18, 2026)

- `cargo build -p download-desktop`: passes.
- `cargo test -p download-desktop`: 12 passed.
- `cargo clippy -p download-desktop`: no warnings in the desktop crate.
- End-to-end smoke test under Xvfb (X11, lavapipe Vulkan) against a local test page with
  `og:video` and `og:image`: the preview fetched the page and thumbnail and showed the card;
  Enter submitted; the file saved byte for byte (SHA-256 matched the source); Queue showed it
  Done with its size; Vault listed it; the completion notification reached D-Bus with title
  "Signal test clip" and body "Saved". Wayland was not exercised in this run.
