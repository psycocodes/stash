# Build requirements

Written 22 December 2026 from the owner's walk through the Android build and a read of the code. `duet/builds` is now part
of `main`, so file paths below are on `main`. What is finished is in [Status](#status).

- **Basis:** causes come from reading code and two screen recordings. Items marked *likely* are not proven yet.
  "Today" describes the code before this work started. [Status](#status) says what has changed since.
- **Look and motion** are picked. Values and rules are in [Decided look and motion](#decided-look-and-motion). An item
  marked **[picked]** follows that section. The owner closed the UI and UX round on 22 December 2026, so no look or motion pick is open.
- **Priority:** P0 blocks a usable build. P1 is needed for the final version. P2 can follow it.

## What ships

1. **Android app** (`app/`, `rust/android`), on phones and tablets
2. **Desktop app** (`rust/desktop`)
3. **CLI and host** (`rust/cli`)
4. **Web app** (`web/app`), which is also what the Android app shows
5. **Browser extension** (`web/extension`), Chromium and Firefox
6. **iOS Shortcut** ([IOS-SHORTCUT.md](IOS-SHORTCUT.md)), through the host

All of them use the one engine in `rust/engine`.

## Status

Update this table in the same commit as the work. "Tested" names what was run, and on what.

| Item | State | Tested |
| --- | --- | --- |
| [Shared data contract](#shared-data-contract) | Done in the engine, `/v1`, the Android bridge and the web hosts. The CLI and the web bundle's screens use the new fields | Unit tests; `download serve` on Linux; the bridge called from the page on an Android 15 emulator |
| N1 GIFs, X5 | Done. X marks its MP4s in a way that hid the video track from Android (repaired since 17 December); desktop and CLI never made the GIF. Without `ffmpeg` they keep the MP4 and say so | Three posts, one with four items, through `serve` and on the emulator; `ffprobe` read every GIF. Not on a real phone; not in the desktop window |
| N2 playlists | Done in the engine and hosts | YouTube playlist, `watch?v=&list=` and Bandcamp through `serve`; `watch?v=&list=` on the emulator, with pause and resume. Remove and a failed item by engine tests only. Not on a real phone; not in the desktop window |
| N3 several links | Done in the engine, `/v1`, the bridge and the CLI. The web, Android and desktop input bars are open | Unit tests, `serve`, emulator |
| E1, E2, E3, E4, E6 | Done in the engine and hosts | Engine tests; E1 stages and E6 also through `serve` or the emulator |
| Screens (`web/app`): decided look and motion, the page's part of A1 to A14, N2 to N4, E5 | Built. A first pass: the native parts listed in [web/app/HOST.md](../web/app/HOST.md) are open | Headless Chrome at five sizes against `web/dev/fake-host.js`, and the main flows against `download serve`; `node --test` in `web/`. Not on a phone or in an Android WebView, Firefox or Safari; no screen reader; sounds not heard |
| N8 Browser extension | Built: popup, menus, several links, whole playlist, options. `node web/extension/build.mjs <dir>` makes the packages. Not signed or in a store | Headless Chromium 160 and Firefox 162 against `download serve`; `node --test web/extension`. Not in a normal window, branded Chrome or Firefox 115; no screen reader |
| N9 Timing | Not started. The Android sheet's "Stop after" row has one choice and does nothing | |
| R1 | Done in the engine. A save of several rows is one line in the log, so a kill keeps all of it or none; a part number cut short is dropped, not read as another part. Open: a kill between the final rename and the record can leave a second copy of a file | `tests/crash.rs`: 200 kills over five runs on Linux, no accepted link lost or doubled, no damaged file. Not a power cut; not on a phone |
| R3 | Done in the engine: the download stops as "disk full", the saved bytes stay, and the queue still opens on the full disk | `tests/crash.rs`: a full 70 MB disk during a ranged and an HLS download, then retry. Not on a phone |
| R5, X1 | Done in the engine. A 403 or 410 on a file, playlist, segment or key reads the page again once, with a fresh connection, and keeps the saved segments | `tests/expired.rs` against a local server. No live YouTube refusal was seen |
| R6 | Peaks on Linux are under the 40 MiB target. Numbers in [BENCHMARK.md](BENCHMARK.md) | CLI process only, live and local. The Android app was not measured |
| X2 | Done: several videos in a post or card, long videos, captions, ended broadcasts. Left out: Spaces, a quoted post's videos beside the post's own, and posts that need sign-in | Live: three card posts, captions on two, a 341 s video, an 858 s broadcast. A running broadcast was not tried |
| X6 | The retry of R5 covers it. The refusal itself could not be reproduced | 28 live downloads of one video on 22 December 2026, no 403. The retry by local test only |
| Site reports: silent X video, Coub, OK.ru, Tumblr | Silent X videos save. Coub takes Coub's own file with sound. OK.ru uses its embed page when the page lacks the player. Tumblr had no engine fault: the error belonged to a Rutube link in the same queue | Live, each file read by `ffprobe`; engine tests |
| Everything else | Not started, or not recorded here | |

## Added by the owner on 22 December 2026

### N1. X (Twitter) GIFs do not work (P0)

A GIF post must save as a file that plays. On Android it is a real, looping `.gif` (`Finalizer.kt`, `toGif`). On desktop and
CLI the choice between `.gif` and a silent MP4 follows what `ffmpeg` can do there, and the row says which it is.
Covers X5. **Done when:** three real GIF posts, one of them in a post with several items, save and open on Android (emulator at
least), desktop and CLI.

### N2. Playlists do not download (P0)

**Done when:** a YouTube playlist link, a `watch?v=...&list=...` link with "whole playlist" chosen, and a playlist from one
other site each queue every item, save them in the playlist's folder and finish. This has to hold on Android, web, desktop and
CLI. One row stands for the playlist and shows how many are saved. One failed item does not stop the others. Pause, resume,
retry and remove on that row act on its items. An empty playlist says "Nothing to save in this playlist".

### N3. Several links at once (P0)

Pasting or sharing text with several links stashes all of them, on every client. The bar says how many it found
("stash 4 links"). Links already in the text twice are taken once. A link that is not supported does not stop the rest, and
the person is told which one it was. The CLI also takes several links as arguments, from a file and from standard input.

### N4. Tablets (P1)

The Android app and the web app use the space from 600 wide. From 840 wide, Queue and Vault show the list and its page side by
side, as the desktop does from 980. No phone layout stretched across a tablet. Both orientations, split screen and folding
without losing the page, the pasted link or the scroll position.

### N5. Sound (P1)

A small set of short interface sounds, made for stash, the same on every client. Off when the phone is silent, and one switch
in Settings turns them off. Sound never plays for something the person cannot see a reason for.

### N6. CLI (P1)

A clear, good-looking terminal interface: the stash arrow and name as ASCII art, live progress for several downloads, readable
errors, and plain output with no colour or motion when piped, with `NO_COLOR` or with `--json`.

### N7. Desktop motion (P1)

Pages, the rail, rows and dialogs move as in the desktop artifact, at 60 fps, and "Less motion" turns it off.

### N8. Browser extension (P1)

Send the page, a link or several selected links to stash from the toolbar button and the right-click menu. Works in Chromium
and Firefox from the same source.

### N9. Timing: part of a video, and when a recording stops (P1)

Agreed on 17 December in "Stash: screens, round 3" (F4 and F10), and left out of this file until 22 December. It lives in
**Customize** only, not on the sheet's strip, because few people use it.

- **Video and audio:** a "Part" row, "Whole" until changed. It opens "Part of the video": Start and End to type into, a bar with two
  handles, "5:35 of 42:10 will be saved", "Find the time on YouTube", and "Use the whole video". The main button becomes
  "Stash this part" with the new size. The length is read ahead, so the bar is ready when the page opens.
- **Live:** a "Stop after" row: when I stop it, after 30 minutes, 1 hour, 2 hours, or at 23:00. It can still be stopped by hand,
  and what was recorded is kept.
- **Playlists:** no Part for the whole list.
- **Engine options:** `start` and `end` in seconds, `stop_after` in seconds of recording, `stop_at` as a Unix time in seconds.
  All optional and checked by `Options::validate`. Without `ffmpeg` a cut may begin at the keyframe before the start, and the
  page says so.
- **Desktop:** the same choices in the card's customize strip.
- **Height (owner, 22 December):** every page of the popup is only as tall as its content: the sheet, Customize, Part and Stop after.
  The mock-ups leave a large gap above the button; do not copy it. The sheet's height moves smoothly between pages, and only a
  page too tall for the screen scrolls, with the button pinned.
- **On the closed sheet:** a chosen part shows next to the length, as "12:30–18:05".

## Shared data contract

Every client reads the same names. The engine owns them. `BridgeJson.kt` (Android) and `serve.rs` (`/v1`) pass them through
unchanged, and [web/app/HOST.md](../web/app/HOST.md) documents them. All new fields are optional, so old `jobs.log` files load.

**On a job**

| Field | Value |
| --- | --- |
| `stage` | `details`, `video`, `audio`, `joining` or `saving`. Only while the job is running or `downloaded`. Never goes backwards within one attempt |
| `thumbnail` | picture address from the site, or absent |
| `error_code` | `refused`, `removed`, `sign_in`, `region`, `network`, `disk_full`, `folder_lost`, `unsupported`, `empty` or `internal`. Set with `error`, cleared with it |
| `attempts` | failed tries so far |
| `missing_subtitles` | caption languages that could not be saved |
| `items` | playlist only: `{total, saved, failed}` |

A playlist's `state` follows its items: `running` while any is running, `queued` while the rest wait, `paused` when all that
are left are paused, and `done` once none is left to run. `done` with `items.failed` above 0 means partly saved. It is
`failed` only when nothing was saved.

**Host methods** (Android bridge name, then `/v1` route)

| Method | Route | Result |
| --- | --- | --- |
| `submit({url \| text, mode?, max_height?, folder?, playlist?})` | `POST /downloads` | `{job, jobs, skipped}`. `text` may hold several links. `job` is the first. `skipped` is `[{url, reason}]`, with `reason` one of the `error_code` words |
| `links(text)` | `POST /links` | `{links:[{url, site}], options}`: what a paste would stash. No network |
| `probe(url)` | `GET /probe?url=` | `{title, site, thumbnail, duration, kind, count}` for the preview, read from the site. `kind` is `video`, `audio`, `photo`, `gif`, `file` or `playlist`, and `count` is a playlist's length. `thumbnail` is something the page can show, as with `thumb` |
| `route(url, type?)` | `GET /route?url=&type=` | `{folder, id, rule}`, with `folder` null for the base folder |
| `rules()` | `GET /rules` | `{rules:[{id, folder, host, type, origin, conflict?}]}` in the order they win |
| `restoreFolder()` | `POST /folders/restore` | tree, with the last removed folder back. An error if there is none |
| `thumb({path} \| {job})` | `GET /thumb?path=` or `?job=` | a small cached picture the page can show, or null |

Until now `submit` returned the job itself. The web app and the extension must use `.job` from the new answer.

## Decided look and motion

Picked by the owner on 22 December 2026. Sizes are in CSS px at a phone width of 378, unless a unit is given. Names in
code style are the keys from the owner's pasted picks, kept so a value can be traced. Change only what is listed here. Where
this section says nothing, the app's current design stays.

### Everywhere

- The action word is **stash**, in lowercase. A button never says "Save" for starting a download.
- Flat and minimal: no glass cards, card shadows or blurred pictures behind text. The floating nav bar is the one exception.
- One header (A11): title 27, weight 600, height 61, round buttons 43 with a gap of 10, count text 12.5.
- The Download page header has only the back button. Rules keeps its add button in the page, not in the header.

### Splash

The logo with the name, nothing else. Speed `spSpeed=1.35`.

### Onboarding

- **Welcome, portrait:** links in the background (`bgSize=63`, `bgDim=13`), name at 58 with tracking -5, "Save anything you
  can link to.", coin 134, vignette `vDark=100 vStart=51 vSoft=36 vCurve=26`. The turn lasts 820 ms and the light leads it.
- **Permissions:** the chips only show status and cannot be tapped. The tick on a granted chip is a muted gray, never teal, and
  needs a cleaner drawing. "Grant permissions" is white. It asks for both, one
  prompt straight after the other. There is no Continue button: the page moves on by itself.
- **Folder:** two buttons, the main one white.
- **Into Home:** the coin opens in 780 ms.
- **Landscape:** the name and the arrow are one centred group: name 73, coin 124, gap 44, tagline shown, no "Get Started"
  label. On the tap the arrow slides left in 720 ms and stays there for the next two pages, still pointing right. It does not
  turn, so there is no light. Then: coin 170, gap 56, text width 386, title 28, spacing 20, buttons in a row.

### Home

- **No name on the page.** The arrow, its dots and one bar.
- The run-down of the arrow stays as it was.
- **Ripple:** one soft wave leaves the arrow each time its light reaches the tip. Only the dots it is passing light up, and it
  thins out on the way. It replaces the earlier swell, which lit the whole circle. Values, for every device: dots at rest 10%,
  brightness 47%, wave width 52, fade behind it 150%, travels 460, takes 3.8 s, one every 2 runs of the arrow, dots grow by 50%
  (`rD=10 rI=47 rW=52 rB=150 rR=460 rT=3.8 rE=2 rG=50`). The travel distance was picked in a 1280 by 800 window, so check it on
  a phone.
- **The dots are a soft disc, never a grid (owner, 22 December).** They thin out towards the disc's edge, and the wave dissolves
  there too, 35% past the resting reach. No dot is drawn outside it, so neither a square nor the page's edge ever shows.
- Bar at the bottom, height 61, **white** button 44 (`#F2F2F0`, text `#0e0e0e`), the copied link inside the bar, preview as a sheet.
- Landscape: one bar at the bottom, arrow at 80%, dots reach 165, moved 15 down.
- The bar's own opening motion plays only between Home and the Vault. From other pages Home just fades in. The bar must not
  shift sideways in landscape.
- Turn off the full-screen landscape keyboard editor for this field, or it covers the page.

### Queue

- The current halftone Spotlight stays, with the boost light running through its dotted edge. Running downloads under the
  first one are lanes with the same halftone.
- Sizes: side 14, top 9, Spotlight 141 high with 14 padding, gap between lanes 7, between sections 24, between rows 8, row
  padding 10, corners 21.
- White progress, step shown as a count, "Pause all" always in the header, failures explained in the row.
- Rows arrive one after the other. A finished one folds away in 560 ms.
- Scrolling: the header and the big card scroll away. A slim bar with the pictures, title, "3 downloading" and percentage
  takes their place, and tapping it returns to the top.
- Landscape: Spotlight 290 wide beside the list, gap 26, header gap 13, row gap 0.

### Finding results, Download page

- Several finished downloads become one message. Tapping it opens the first one. The Download page moves to its result by
  itself.
- The Download page keeps its current design with these gaps: marble 148, title 20, then 22, 18, 22 and 24 between parts,
  side 20, bottom 23. It needs its own landscape layout.
- The speed, time left and size strip is **outlined**, as in the original design, not a filled card.
- The page background is the same colour as the Queue.
- **Result:** the dots behind the ticket span the whole page and fade out softly at its edges. The picture has a subtle paper
  grain over it. Both apply to phone and desktop.

### Vault, Rules, Settings

- Folders and files keep the original design. Add thumbnails to files that have one. Only the New folder section changes.
- Search opens from a button, with the plus above it. Header buttons are icons: new folder, rules, sort, search. Side 14, gap
  12, corners 14, tile height 104.
- Rules is a full page, and **each rule is a sentence**: "If it's **video** from **youtube.com**, save it to **YouTube**."
  Adding one means filling in that sentence: "If it's ... from ..., save it to ...", where each blank opens its choices. This is
  the Sentence design from the "Vault (Glass and Matte)" artifact. It replaces the plain rule rows in the desktop artifact.
- The page also has "Where would this go?". The rules stay in the order they win.
- "Buy me a coffee" appears once, at 50 saves.

### Nav bar

- **Floating:** glass with a blurred background and a faint glass border. Height 64, width 89%, 8 from the bottom, corners 40.
- **Flush:** solid, height 62, with the blur above it.
- Icons 23, pill 74 by 42, no labels. New folder and nut icons. The fade above the bar is 169 high, 100% strong, blur 24.
- Landscape keeps the current side rail.

### Nav bar motion

From the owner's recording. This replaces the earlier "trace" motion. One number, the finger's place along the bar in tabs
(0 to 3), drives every part, so nothing can drift apart.

1. **Press:** the pill squashes to about 0.86 and a white chip with the tab's name rises out of it above the bar.
2. **Drag:** the pill follows the finger. It stretches along the bar and thins with speed. Icons fill in as it passes and
   empty after it. The tab that was open keeps a faint pill.
3. The chip follows a little later than the pill. Its word changes at the halfway point and its width follows.
4. The page slides slightly and fades out, and Home's bar fades with it. A large dim icon of the nearest tab moves through the
   middle of the page with the finger.
5. **Release:** the nearest tab opens. The chip drops back into the bar and fades.

A tap still opens a tab at once. A cancelled touch returns to the open tab. With animations off, the pill jumps and the page
only fades.

**Done when:** a 60 fps recording on a mid-range phone keeps the pill under the finger, and TalkBack still sees four plain tabs.

### Empty Queue and Vault

Two small animated glyphs on a 13 by 9 grid of the arrow's squares, on every device. They replace the magnifier and the box.

- **Queue: "Tea break"**, a cup with steam. "Nothing in the queue. Paste a link on Home and it shows up here."
- **Vault: "Someone inside"**, a folder with two eyes that look around and blink. "Nothing stashed yet. What you stash lands
  here, sorted by your rules."
- Gray, size 60%, speed 95% (`q=tea v=peek z=60 s=95 c=gray`). At 60% the drawing is 84 wide and 60 high on the phone preview,
  which was 252 wide, so scale it to about 126 by 90 on a 378 wide phone and check it there.
- With animations off they show one still frame.

Each function gives how lit a square is, 0 to 1, at column `c`, row `r` and time `t` in seconds, already multiplied by the
speed. Below 0.06 the cell is a faint dot. Otherwise it is a rounded square of side `cell * (0.3 + 0.46 * v)`, opacity
`0.35 + 0.65 * v`, from `rgb(104,104,102)` to `rgb(226,226,222)`.

```js
const clamp = v => Math.max(0, Math.min(1, v)), saw = (t, n) => ((t % n) + n) % n;
const sm = (a, b, x) => { x = clamp((x - a) / (b - a)); return x * x * (3 - 2 * x) };
const stops = (t, l, hold, go) => { const n = l.length, u = saw(t / (hold + go), n), i = Math.floor(u);
  return l[i] + (l[(i + 1) % n] - l[i]) * sm(hold / (hold + go), 1, u - i) };
const blink = t => saw(t, 3.4) > 3.24;
const inFolder = (c, r) => (r === 1 && c > 0 && c < 6) || (r > 1 && r < 9 && !(r === 8 && (c === 0 || c === 12)) && !(r === 2 && c === 12));
const tea = (c, r, t) => { if (r === 4 && c > 1 && c < 10) return .9; if ((c === 2 || c === 9) && r > 4 && r < 8) return .7; if (r === 8 && c > 2 && c < 9) return .7; if ((r === 5 || r === 7) && c === 10 || (r === 6 && c === 11)) return .5; if (r < 3) for (const s of [4, 7]) if (c === s + Math.round(.7 * Math.sin(r * 1.5 + t * 2 + s))) return (.25 + .35 * (r / 2)) * (.7 + .3 * Math.sin(t * 1.3 + s)); return 0 };
const peek = (c, r, t) => { if (!inFolder(c, r)) return 0; const x = Math.round(stops(t, [0, -2, -2, 0, 2, 2], .7, .16)), e = c - x, eye = (e === 4 || e === 8) && (blink(t) ? r === 5 : r === 4 || r === 5); return eye ? 1 : .22 };
```

## Desktop

`rust/desktop` draws its own screens, so this is a target for it, not something it does today. The desktop artifact shows
the phone's decisions in a window. The owner has signed it off, with the changes above.

- **Window:** 1280 by 800, smallest 760 by 600, no app name in the title strip.
- **Rail:** 56 wide on the left edge, centred. It has the same motion turned upright: drag along it, and the name comes out on
  the right. Hovering shows the name too.
- **From 980 wide:** a list with its page beside it, for Queue and Vault. Narrower windows show one at a time.
- **Onboarding:** the landscape phone sizes scaled up together. It asks only for notifications.
- **Sheets** become small dialogs in the middle. "Hold" becomes right click, and "tap" becomes click.
- **Short windows:** the ring, the picture and the gaps on the Download page shrink first, so its buttons stay in view.
- **Customize before stashing:** Format, Quality and Subtitles sit on the link's card (owner, 22 December).
- **Home:** bar at the bottom, arrow 150%, resting dots reach 260 (`hb=bottom hK=150 hR=260 hY=0`).
- **First run size:** 145% (`oz=145`).
- **Queue:** list and page side by side, list 400 wide (`qd=page qL=400`).
- **Download page:** 410 wide, space between parts 85% (`jW=410 jG=85`).

## Order of work

1. `duet/builds` into `main`, with the engine and Android tests passing.
2. P0 bugs that need no design choice: N1, N2, N3, A1, A2, A3, A4, B2.
3. The engine and bridge data the new screens need: the shared data contract, E1, E2, E3, B1.
4. The screens: A5 to A14.
5. Reliability on real devices: R1 to R6.
6. Site gaps: X1 to X9.

## Engine

### E1. Real stages for a download (P0)

**Today:** the engine reports queued, running, paused, downloaded, done, failed or canceled
(`rust/engine/src/jobs.rs`, `State`). `stepIdx` in `web/app/src/job.js:49` guesses the step from the percentage:
under 72% is "Picture", over it is "Sound". "Saving" is never shown.

**Needed:** a `stage` on each job: `details`, `video`, `audio`, `joining`, `saving`. The engine sets the first three.
Android's `Finalizer.kt` reports `joining` and `saving`.

**Done when:**
- The Queue spotlight and the Download page show the same stage, from the same field.
- An audio-only download never shows "Picture", and a single-file download never shows "Joining".
- Video and audio that download side by side show one agreed stage, and it never goes backwards.
- Old `jobs.log` files still load, as with the other added fields.

### E2. Thumbnail on the job (P0)

**Today:** the extractor knows the thumbnail (`model.rs`, `Media.thumbnail`) and the share sheet receives it
(`rust/android/src/share.rs`), but `Job` has no such field. Every marble is one of six gradients picked from the link
(`marble()` in `web/app/src/util.js`).

**Needed:** `thumbnail` on `Job`, set once the details are known. For a playlist, use `first_thumbnail`.
Some marble and spotlight looks also use one flat colour taken from that picture. Read it from the cached image once
and keep it with the job. The picked Queue lanes use the picture itself, so build this only if a screen needs it.
Pass it through `BridgeJson.job` and `/v1/downloads`.

**Done when:** a job from a site with a thumbnail shows it in the Queue, on the Download page and in Done, including
after a restart. A job with none falls back to the colours.

### E3. Failure details fit for a report (P1)

**Today:** `Job.error` is text for people and `attempts` counts tries.

**Needed:** a stable error code beside the text (refused, removed, sign-in needed, region, network, disk full, folder
access lost, unsupported, internal), plus the extractor name.

**Done when:** the app can build a report with site, code, tries, app version and Android version. The report has no
cookies, tokens or local paths. The link is included only if the person ticks a box.

### E4. Rules: what is missing (P1)

**Today:** the rules engine exists and works out the folder from site and type (`rust/engine/src/rules.rs`,
`Engine::route`). Create, rename, move, colour, take over a rule and delete are there. `Tree::restore` exists.

**Needed:**
- One ordered list of all rules, in the order they win, for the new Rules page.
- "Where would this go?" for a pasted link. `Core.route` answers this in the engine but is not in the Android bridge.
- Undo after a folder is deleted, using `restore`.
- A clear answer to "does this move old files?". Today a rule only affects new downloads. Keep that and say so.

### E5. Missing captions are silent (P1)

`Job.missing_subtitles` is filled in and no screen shows it. Show "Saved without English captions" on the row and on the
Download page.

### E6. "Do it now" lets the others keep going (P1, decided)

**Today:** the engine holds every other download while a boosted one runs (`Job.priority`).

**Needed:** the boosted download goes first and the others keep running. If every slot is taken, the last running one goes
back to waiting.

## Android bridge

### B1. New bridge methods (P0)

`StashBridge.METHODS` has no way to do these:

| Method | For | Notes |
| --- | --- | --- |
| `thumb(path or job id)` | Marbles, Vault tiles | `web/app/HOST.md` lists it, but `host-android.js:30` returns `null`. The WebView blocks all remote content on purpose, so serve a small cached local image. |
| `route(url)` | The rules test | Wraps `Core.route`. |
| `shareFile(path)` | Share on the Download page | Today "Share" sends or copies the link, not the file. |
| `compose(kind, body)` | Email reports | The host opens only `http` and `https` links, so `mailto:` does nothing. |
| `openSystem(kind)` | Battery and notification settings | Both rows do nothing today. |

"Buy me a coffee" and a GitHub issue need no new method. `HostActivity` already opens an `https` link in the browser
when the person taps it.

**Thumbnails, done when:** photos, GIFs, video frames, audio covers and PDF first pages all appear. The cache has a size
limit. Scrolling 500 files stays smooth on a mid-range phone. A missing or broken file shows its type instead.

### B2. Settings that do not save or do nothing (P0)

| Setting | What happens now | Cause |
| --- | --- | --- |
| Progress, Finished, Failed, Sound | Reset when the app reopens | `AppSettings.merge` ignores unknown keys |
| Haptics, Less motion | Reset, and change nothing | Same |
| At once, 9 or more | Error, and the number does not change | The page goes to 11 (`settings.js:66`), Android stops at 8 (`AppSettings.kt:12`), and `save()` has no error handling |
| Battery | Nothing | No click handler |
| Android notification settings | Nothing | No click handler |
| Folder rules | Opens the Vault | There is no Rules page yet |
| Finished rows, Licenses | Look tappable, do nothing | No action |

**Done when:** every row either works after a restart or is gone. The number stepper stops where Android stops.
Notification switches control the matching Android channel.

## Android screens

### A1. Onboarding to Home cuts off a side (P0)

**Seen:** a strip of the background wall shows at one edge while the page changes. The arrow jumps in size, and the nav
bar pops in.

**Likely cause:** `.vig` (`web/app/src/css/onboarding.css:21`) is 2.5 times the screen width with a 3000 px shadow, and it
is scaled while it animates. The strip matches such a large layer losing tiles. Separately, onboarding is removed and Home
is mounted as a new page, so nothing carries over.

**Needed:** draw the dark glow as one full-page gradient. Mount Home underneath first, then start its arrow at the exact
place, size and colour of the button's arrow. The motion is picked: the coin opens into Home in 780 ms.

**The flow it has to follow (owner, 2026-12-22).** One arrow, never cut or swapped:

1. Page 1: the arrow points right in the middle of the page. The coin is the button, with "Get Started" under it.
2. On the tap, light leaves the arrow's tip and runs down the coin's edge. The arrow turns after it, with a bounce, and
   points down. The streak belongs to this turn only. It is not an idle loop.
3. Pages 2 and 3: the arrow keeps its place and points at the real buttons, which sit directly under it. The coin itself
   does nothing there.
   Landscape and desktop differ: see [Onboarding](#onboarding).
4. Finish: the same arrow takes the accent colour and becomes the logo on Home, with the dots around it.

The wordmark is Bricolage Grotesque, lowercase, on the splash and on Welcome. Home has no name. The look is flat: no glass,
no card shadows, no blurred pictures behind text.

**Done when:** a 60 fps recording in portrait and landscape shows no strip, no jump and no colour change.

### A2. Colour breaks at the status bar and gesture handle (P0)

**Cause:** the host keeps the page clear of the bars and paints them in the page's `#app` colour, `#111`. Onboarding is
black, the Vault is `#0e0e0e` and the flush nav bar is `#141414`.

**Needed:** the host already supports a full-screen page. Add `<meta name="stash-insets" content="css">`, use
`--safe-top`, `--safe-right`, `--safe-bottom`, `--safe-left` and `--safe-keyboard`, and use one page colour everywhere.

**Done when:** there is no visible edge on any screen, with gesture and three-button navigation, in both orientations,
with a display cutout, and with the keyboard open.

### A3. Home replays its opening every time (P0)

`home.js:31` plays the bloom on every visit. Play it once, straight after onboarding. Every later visit starts idle.
Also stop the layout jumping when the clipboard is read.

### A4. A download started in the app should open the Queue (P0)

`home.js:70` opens the Download page. Go to the Queue, with the new row arriving. Sharing from another app does not change.

### A5. Home **[picked]** (P1)

The link preview must open as a tray and never cover the text box. Today it is squeezed in above the box. Remove the name
from the page. The button says "stash".

### A6. Queue **[picked]** (P1)

- Pause, resume and retry on every row as icons, and a way to remove a failed row. The bridge supports all of these.
- "Pause all" as a normal header button, or gone.
- An animated glyph when the Queue is empty. See [Empty Queue and Vault](#empty-queue-and-vault).
- Spotlight for several downloads, the finish motion, the opening motion, the boost and all spacing.
- Update rows in place. `render()` in `queue.js` rebuilds the whole list on every change, which breaks motion and presses.

**Done when:** ten downloads finishing within ten seconds keep the list steady, and nothing moves under a finger.

### A7. Failure help **[picked]** (P1)

After three failed tries, offer "Send a report" and "Remove". Show the full report before it goes. Nothing is sent on its
own. Needs E3 and a destination (see Decisions).

### A8. Download page **[picked]** (P1)

Remove the three dots, which only copy the link. Copy the link from its own line in the details. Tapping the marble spins a thumbnail or
changes a plain marble's colour, and nothing else on the page reacts. Apply the spacing.

### A9. Finding results **[picked]** (P1)

Build the chosen way in. It must merge several finished downloads into one message and must not open a page after each.

### A10. Vault **[picked]** (P1)

Thumbnail tiles (B1), search at the bottom that opens from a button, the plus button, sort, view and rules in the header,
and a Rules page listing every rule. Rules can only be reached by holding a folder today.

### A11. One header (P1)

One shared header for Queue, Vault, Settings, Download and Rules. No page sets its own title size, button size or margin.

### A12. Nav bar **[picked]** (P1)

Content fades and blurs behind the bar. Floating has a faint glass border. New folder and settings icons, the picked sizes,
and the [drag motion](#nav-bar-motion).

**Check on a device:** background blur is costly in a WebView. If it drops frames, use the gradient alone.

### A13. Splash **[picked]** (P1)

Android's own splash already shows the arrow (`themes.xml`, `AppTheme.Starting`). It can only show an icon on one colour,
so it must be the still first frame of the picked motion. The page then takes over from the same position.

**Done when:** a cold start shows no blank frame and no jump, and the splash never delays a page that is ready.

### A14. Landscape **[picked]** (P1)

Onboarding, Home and the spotlight need their own layouts. Today the words sit under the arrow and the folder button falls
off the bottom. Turning the phone midway must keep the step, the pasted link and the scroll position.

### A15. Buy me a coffee **[picked]** (P2)

Show the card once, at 50 saves, and remember "Not now". Check Google Play's payment
rules for tips before any Play Store release.

## Reliability on real devices

| | Requirement | Priority |
| --- | --- | --- |
| R1 | Killing the app mid-download resumes from the saved bytes, with no lost or doubled rows | P0 |
| R2 | Losing access to the chosen folder pauses the Queue and asks once, then carries on | P0 |
| R3 | A full disk stops with a clear message and keeps what can be resumed | P0 |
| R4 | Folders that cannot rename a file (some SD cards and cloud folders) still save, by copy | P1 |
| R5 | A media address that expires during a pause or a refused request is fetched again before failing | P1 |
| R6 | Memory while downloading: 40 MiB target, 62 MiB last measured | P2 |

Each needs a recording or log from a real phone. Test on at least one Android 10 to 12 device and one current one.

## Site gaps

Carried over from [PRODUCTION.md](PRODUCTION.md) and the earlier audit. Check each again before starting, because sites
change.

| | Gap | Priority |
| --- | --- | --- |
| X1 | YouTube: an immediate refusal is not retried with a fresh address | P0 |
| X2 | X: posts with several videos, long videos, broadcasts, captions | P1 |
| X3 | Live streams: separate audio, pause and resume | P1 |
| X4 | Captions delivered in DASH segments | P1 |
| X5 | GIF saves reported "missing video track". Recheck, then fix | P1 |
| X6 | Dailymotion refusals (403) | P1 |
| X7 | Vimeo channels and encrypted streams. DRM-protected video stays out of scope | P2 |
| X8 | YouTube bare video IDs | P2 |
| X9 | Not confirmed from this network: TikTok, Streamable, YouTube live, Bilibili live, TVer, PBS, personal OneDrive links | P1 |

## Out of scope here

iPhone and the web app use `download serve` on the owner's computer. That already has pairing tokens, the Queue, the Vault,
file downloads and folder rules (`rust/cli/src/serve.rs`). It has its own backlog.

## Decisions needed from the owner

1. **Where do reports go?** The GitHub repository is private, so other people cannot open issues there. Give a support
   email, a separate public issues repository, or both.
2. **Which tip page** does "Buy me a coffee" open?
3. **PeerTube captions:** save them by default, or only when captions are turned on?
4. ~~**An empty YouTube playlist:** an error, or finished with nothing to save?~~ Settled: an error with the code `empty`.

## Before calling it finished

- `./gradlew :app:assembleDebug`, the Android unit tests and the engine tests pass.
- Every screen is recorded on a real phone in portrait and landscape, next to the picked version in the artifact.
- "Remove animations" in Android settings turns motion off everywhere.
- TalkBack can reach and name every button. Text stays readable at the largest font size.
- None of the stand-in thumbnails from the artifacts are in the APK.
