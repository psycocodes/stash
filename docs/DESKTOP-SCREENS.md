# stash desktop: screens, states and build

The desktop app lives in `rust/desktop` (crate `download-desktop`, binary `stash`). It is a
GPUI 0.3 window that runs the shared Rust engine in-process: a background runner thread drives
downloads, and the window follows `Engine::wait_changes` so the pages stay live. The app name is
lowercase **stash** everywhere, the window title included.

The look is the locked artifacts (Onboarding, Onboarding background, Home, Download page, Queue,
Vault, Settings). Each page is built from its own artifact: the same colours (`theme.rs`), Geist
and Geist Mono, sizes, spacing and motion. Motion moves and fades only; with **Less motion** on,
nothing moves. Where GPUI cannot draw something the artifact does, the closest drawing is used and
listed under **Known differences**.

Status words: **Built** works in this branch and was exercised on Linux. **Partial** works but
is missing something named. **Not built** is not here.

## Window and navigation (Built)

- One window, 1280×800, minimum 760×600, single instance through a data-folder lock (a second
  start shows the reason in the window).
- Navigation is the artifact's tab bar turned into a **rail**: four icon tabs (Home, Queue with
  its red badge, Vault, Settings) in a 56 px pill on the left edge, centred vertically. Keys:
  Ctrl+1..4 (Cmd on macOS), Ctrl+V pastes a link, Ctrl+Q quits.
- **Home shows only Home on every size.** Queue and Vault are list + detail on wide windows
  (980 px and up) and one pane with a back button below that.
- Dropping files on the window copies them into the base folder and records them in history.
- Notifications (done, failed) use the system notification service, each one switchable in
  Settings.

## Onboarding (Built)

The desktop frame from the Onboarding artifact: the centred 420 px stack over the **wall
version c** (cards 179 px, gap 14, drift, opacity .85, brightness .65), the 24 px grid backdrop,
artworks at 65 %, vignette 90 / 70 / 50, softness 45.

| Step | What shows |
| --- | --- |
| 1 | The logo disc with the run-down light on the arrow, **Get Started** (17 px) and "Press the button" |
| 2 | The arrow turns down (the one allowed bounce), "stash", the **Notifications** chip, white **Grant Permissions**, "skip for now". Grant turns notifications on and the chip shows ✓ |
| 3 | "default: Downloads/Stash", **default folder** (recommended) or **choose folder** (the system folder picker) |
| Done | **Settle**: the wall falls away, the arrow settles teal into Home's position and Home rises in |

The two-bar indicator is the **Bar** indicator. Finishing writes `onboarded: true` to
`desktop.json`, so it shows once.

## Home (Built)

Halo dot grid with **Bloom** start and **Ripple** idle in **Android teal**, the name "stash" and
"Paste a link to save it", the 64 px paste field (round paste button that turns into the
download button) and the three examples under it ("Or try one"). A copied link shows the
"Copied just now" hint above the field. Typing or pasting reads the link with the engine and
shows the embed card (thumbnail, title, site, length) above the field. Enter or the button
stashes it: "Added to Queue" and the Download page for that job opens in Queue.

## Download page (Built)

Opened from Home or a Queue row, from the real job.

| State | What shows |
| --- | --- |
| Running | Slides in 28 px. Title and "site · format · size", the dot ring with the progress head round the ball (thumbnail when there is one, otherwise the marble ball in the type colour), the big mono %, the caption, the five-stage timeline (Details, Picture, Sound, Joining, Saving), SPEED / LEFT / SIZE (speed and time left are worked out from how fast the size grows), Saves to, **Pause** and **Cancel**; a queued job also has **Do it now** with the bolt |
| Paused / failed | The note slides up (failure: one small shake), **Resume** or **Retry**, **Remove** |
| Saved | The **Notched** ticket slides up: Full frame picture (thumbnail) or the Line card art, title, site and time, the dotted tear, Size / Format / Took / Saved to, then the four square tiles: **Open** (system app), **Share** (copies the file's location), **Folder** (shows it in the file manager), **Link** (opens the source). Faint still dots behind |
| Menu | ⋯: Copy link, Remove |

## Queue (Built)

- **Spotlight** card for the lead download: "N DOWNLOADING · SITE", DONE %, title, speed, size and
  folder, the **Long tail** dotted rim; red edge for a live recording. The lead finishing plays
  **Steps down** ("Saved", then the next one); **Do it now** plays **Push in**.
- Rows under it for the other running jobs, then **NEEDS YOU**, **UP NEXT** and **DONE** with
  counts. Rows: ball (or thumbnail) 46 px, title, meta, thin progress, number, and per state
  Retry / Resume / Do it now / the bolt. A held row says "Waits for the first one".
- The **slim bar** slides in once the spotlight scrolls away: up to two balls, then +N, the count
  and the lead's number. Tap it to jump back.
- Finished rows stay until **Clear done**. The round button pauses or resumes everything.
- Wide: list on the left (392 px), the Download page of the selected row on the right.

## Vault (Built)

The real base folder through `download_engine::vault::list` and the folder tree
(`Engine::folders` / `edit_folders`).

- Folders in the classic shape: the **Poster** gradient sleeve (six palettes, grain, the slow
  flow), the solid front, the **Album** label (name, kinds, item count, size), the rule pill.
  Hover opens the flap a little; pressing presses it.
- Files are **Line** cards at folder size in their type colour (video, audio, photo, gif,
  playlist, captions, file); photos show themselves.
- Filter chips All / Video / Audio / GIF / Playlists. Opening a folder slides in 28 px; the
  header gets a back button. Folders and items rise in, 50 ms apart.
- Right-click (or hold 480 ms) on a folder: **Add rule / Edit rule**, **Rename**, **Colour**.
  The rule sheet sets a site or a type (or no rule) and says the rule as a sentence; **+** makes
  a new folder with a live preview, name, rule and colour. Rename renames the folder on disk too.
- Empty Vault and empty folders show the sad open box.
- Wide: the folder tree on the left (232 px).

## Settings (Built)

Grouped cards in a centred column. DOWNLOADS: **At once** stepper (1 to 6, default 3; it really
limits the workers, with a note past 5), Video quality (Best / 1080p / 720p / 480p), Saves as
(video with its sound / audio only), Subtitles, Plays everywhere (H.264 + AAC). SAVING: Base
folder (system folder picker), Folder rules (opens Vault), Finished rows. NOTIFICATIONS: when a
download finishes, when something fails. LOOK & FEEL: Less motion. PRIVACY. STORAGE: space used,
app data. ABOUT: version, engine, licences. Quality, audio and subtitles go to the engine
through `set_prefs`.

## Known differences from the artifacts

GPUI 0.3 has no CSS transforms on elements, no radial gradients, no masks and no backdrop blur.

- **Ticket tilt:** the Saved ticket comes in with Slide up but rests level, not at −1.5°: GPUI
  cannot rotate a laid-out element (text included).
- Radial pictures (vignette, the text patch, blobs, marble balls, grain, the wall art) are drawn
  on the CPU into images once and painted; the result matches the artifact closely but the
  Poster blobs are approximated (no CSS `blur`, so their soft edge is baked in).
- Rotations (onboarding arrow, folder flap) are computed per square or per path point.
- The Queue spotlight's 6 px hole mesh over the picture is a plain dark veil.
- The hold menu dims the whole page, the held folder included (the artifact keeps it above the
  dim).
- Not built: Vault search and sort, Move / Select / Delete in the hold menu, file hold menus,
  "From a file" colour for new folders, the leave animation when going back.
- Queue rows show a thumbnail only for links read on Home in this session (the engine does not
  keep the thumbnail URL on the job); otherwise the marble ball in the type colour.
- Text selection and IME composition in the fields are not built (keys: Left, Right, Home, End,
  Backspace, Delete, Enter, Escape, Ctrl+V).

## Build and run

Rust 1.100.1 (Rust 1.97 fails on `gpui-macros` 0.3.0). GPUI is pinned: `gpui = "=0.3.0"`,
`gpui_platform = "=0.3.0"`.

```sh
cd rust
cargo +1.100.1 test -p download-desktop
cargo +1.100.1 build -p download-desktop --release
./target/release/stash
```

`STASH_DATA` overrides the data folder (settings in `desktop.json`). The default base folder is
`~/Downloads/Stash`. FFmpeg on `PATH` is needed for joining picture and sound and for Plays
everywhere.

### Linux (Wayland and X11)

Packages (Ubuntu/Debian):

```sh
sudo apt install pkg-config clang libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libx11-xcb-dev libxcb1-dev libvulkan-dev mesa-vulkan-drivers libfontconfig-dev \
  libfreetype-dev libssl-dev libzstd-dev
```

Rendering uses Vulkan. Notifications go over the XDG notifications D-Bus interface.

### Windows

On Windows, with the MSVC toolchain (Visual Studio Build Tools, C++ workload and Windows SDK,
which brings `fxc.exe`):

```sh
cd rust
cargo +1.100.1 build -p download-desktop --release
# target\release\stash.exe
```

Cross-building from Linux with `--target x86_64-pc-windows-gnu` (MinGW) compiles the Rust but
stops in `gpui_renderer_d3d11`'s build script: release builds compile the Direct3D shaders with
`fxc.exe`, which only runs on Windows. It works from Linux once `GPUI_SHADERS_DIR` points to the
eight `.cso` files from a Windows build's `gpui_renderer_d3d11` `OUT_DIR`:

```sh
GPUI_SHADERS_DIR=/path/to/cso cargo +1.100.1 build -p download-desktop --release \
  --target x86_64-pc-windows-gnu
```

### macOS

On a Mac with the Xcode command line tools (`xcode-select --install`) and the Rust 1.100.1
toolchain:

```sh
rustup toolchain install 1.100.1
rustup +1.100.1 target add aarch64-apple-darwin x86_64-apple-darwin
cd rust
cargo +1.100.1 build -p download-desktop --release --target aarch64-apple-darwin
cargo +1.100.1 build -p download-desktop --release --target x86_64-apple-darwin
lipo -create -output stash \
  target/aarch64-apple-darwin/release/stash target/x86_64-apple-darwin/release/stash
```

Rendering uses Metal; text uses `font-kit`. Not built here: macOS cannot be cross-built from
Linux (it needs Apple's SDK and Metal shader compiler).

### Licence

The bundled Geist and Geist Mono fonts are under the SIL Open Font License 1.1
(`rust/desktop/assets/fonts/OFL.txt`). GPUI is Apache-2.0. The logo disc and the empty-Vault box
come from the owner's artifacts.

## Verified on Linux (December 20, 2026)

- `cargo +1.100.1 test -p download-desktop`: 31 passed. `cargo test -p download-engine -p
  download-cli` (stable) passes.
- `cargo +1.100.1 build -p download-desktop --release`: no warnings.
- Under Xvfb (X11, lavapipe Vulkan) at 1440×900, 1280×800 and 860×720, driven with xdotool,
  with a scratch `STASH_DATA`, a scratch base folder with made-up files and links to a local
  test server (a fast 8 s test clip and a slow 40 MB stream) and to a closed port: onboarding
  all steps and Settle, Home with the embed card, Download page running / failed / saved,
  Queue with spotlight, rows, Up next and Done, Vault with folders, an open folder, the
  right-click menu, the rule sheet and the New folder sheet (it made the folder), Settings.
  The onboarding frames were compared with the artifact's desktop frame at 1440×900.
- Windows cross-build: see Windows above. macOS: not built.
