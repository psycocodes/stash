# stash desktop: screens, states and build

The desktop app lives in `rust/desktop` (crate `stash-desktop`, binary `stash-desktop`). It is a
GPUI 0.3 window that runs the shared Rust engine in-process: a background runner thread drives
downloads, and the window follows `Engine::wait_changes` so the pages stay live. The app name is
lowercase **stash** everywhere, and no page shows it.

The look and motion follow [BUILD-REQUIREMENTS.md](BUILD-REQUIREMENTS.md) and
[UX-GUIDE.md](UX-GUIDE.md) and the owner's desktop mock-up. Geist and Geist Mono, with Bricolage
Grotesque for the wordmark on Welcome. With **Less motion** on, nothing moves. Where GPUI cannot draw something, the closest drawing is used
and listed under **Known differences**.

## Window and rail

- One window, 1280×800, at least 760×600, one instance per data folder.
- The rail (Home, Queue with its badge, Vault, Settings) is a pill on the left edge, centred. Its
  pill follows the open tab and stretches as it moves; hovering shows the name. Dragging it fades
  the page and shows large icons; letting go opens the nearest one.
- Keys: Ctrl+1..4 (Cmd on macOS), Ctrl+V pastes a link, Ctrl+Q quits, Escape closes a dialog,
  menu or search. Tab and Shift+Tab move the focus, Enter and Space press what has it.
- A popup (the link's card, a dialog) is only as tall as its content and moves to a new height. Only
  a body too tall for the window scrolls; a dialog's head and buttons stay.
- From 980 wide the Queue and the Vault are side by side. Below that they are one pane with a way
  back.
- Dropping files on the window copies them into the base folder and records them in history.

## First run

Step 1: links drift behind the arrow coin; pressing it starts. Step 2: the arrow slides left
(drawn at up to 145% of the phone's size) beside the Notifications choice. Step 3: the default
folder, or another one from the system picker. Then the coin opens into Home, where the bar and the
rail come in. It shows once.

## Home

The arrow (150%) in a soft disc of dots with the travelling ripple (no dot is drawn more than 35%
past the resting reach), and one bar at the bottom with a white button. A copied link shows in the
bar as a chip. A typed or copied link is read in place and shown in a card above
the bar: picture, title, site, length and the folder it will go to. A link inside a playlist offers
**Just this video / Whole playlist**. Several links show as a list and the button reads
**stash N links**. Links the engine does not support are named, not dropped silently.
**stash** queues everything and opens the Queue.

The card also has **Format** (Video, Audio), **Quality** (Best, 2160p down to 480p) and
**Subtitles** (On, Off), one choice for every link in the bar. They start from Settings; words typed
around a link ("audio", "720p", "no subs") set them, and a choice made on the strip stays until
those words change. Audio leaves only Format. A GIF, a photo, a file or a sound has no strip. Copied
links stashed straight from their chip take Settings. Arrow keys move in an open list, Escape closes
it.

## Queue

- The Spotlight holds the lead download: halftone over its picture, progress round its dotted edge,
  the boost light after **Do it now**, and "Saved" when it finishes. A live recording has a red edge.
- The other running downloads are lanes under it, then **Now** (paused), **Needs you**, **Up next**
  and **Done** (**Done today**). Rows arrive one after the other and fold away. A playlist is one row
  summed from its items.
- Scrolling the Spotlight away brings in a slim bar; tapping it goes back.
- The round button pauses or resumes everything. **Clear done** removes finished rows, never files.
- Right-click a row for its actions.
- Failed rows say why in the words for their `error_code`, with that code's one action. When the save
  folder cannot be opened, a dialog asks for a folder once; choosing one retries everything it stopped.
- Empty: the **Tea break** glyph.

## Download page

Beside the list from 980, or its own page. While running: dot ring round the marble or picture,
percent, five stages, an outlined Speed / Left / Size strip, where it saves, its link and two
buttons, on the Queue's background. A playlist has a dot per item and lists them; a live recording
has a clock ring. A failure shows the reason and its action. Saved: a ticket with the picture (paper
grain over it), size, format, time taken, link and folder, the line "Saved without … captions" when
some are missing, and **Open / Share / Folder / Link**, over still dots that fade at the page's
edges. Share copies the file's path.

## Vault

The real base folder. Folders are gradient sleeves with grain behind a dark front, files are cards
in their type colour with a picture when there is one.

- From 980 the Vault is on the left and the open folder on the right.
- Type chips, sort (Newest, Oldest, Name, Largest, Type; remembered) and search.
- **New folder** and **Edit folder** dialogs: name and colour.
- Right-click a folder: **Add / Edit rule**, **Rename**, **Colour**, **Remove folder** (its files
  move up one level; **Undo** in the toast). Right-click a file: **Open**.
- Empty: the **Someone inside** glyph.

## Rules

Reached from the Vault's **Rules** button or Settings. Each rule is a sentence, in the order they
win, and leaves out what the rule does not ask about; a new one is made by filling in the same sentence. **Where would this go?**
tries a link. With no rules, one button adds the [starter folders](RULES.md#starter-folders). First run adds them as well.

## Settings

Grouped cards in a centred column. Downloads: **At once** (1 to 6, default 3, with a note past 5),
**Video quality** and **Saves as** (each a dialog), Subtitles, Plays everywhere. Saving: **Base
folder** (a dialog that opens the system picker), Folder rules, finished rows. Notifications: when a
download finishes, when something fails. Look and feel: **Sounds**, **Less motion**. Then Privacy,
Storage, About.

About ends with links to GitHub and the tip page. A coffee card shows once after 50 saves, on Home above the bar.

## Sounds and notifications

The files in `web/app/assets/sounds`: stashed, done, all done, failed, a tap for every button and a tick when a drag along the
rail passes a tab. Endings within 300 ms
are told together, there are 4 s of quiet between sounds, they play only while the window has focus,
and the **Sounds** switch turns them off. Linux plays them with `pw-play`, `paplay` or `aplay`,
macOS with `afplay`; a missing player or audio device is not an error. Windows uses `PlaySoundW`,
which plays one sound at a time. No audio crate is added.

Notifications go through the system service; clicking one opens its download in the Queue.

## Motion

The values are UX-GUIDE section 3, timed by the clock, not by frames. Frames are asked for only
while something moves; Home, a running download and the two empty glyphs are the ones that keep
going. `STASH_FRAMES=1` prints the time between frames.

## Known differences

- GPUI 0.3 cannot rotate or scale a laid-out element, and has no radial gradients, masks or blur:
  the ticket rests level, menus fade without scaling, and soft pictures are drawn into images once.
- GPUI has no letter spacing, so the wordmark sits a little wider. It is Bricolage Grotesque at the
  variable file's own default cut (ExtraBold, not the mock-up's 700).
- The card's strip has no **Part** column yet (N9 timing is not built).
- The Vault's folder gradients do not drift.
- The empty Vault has no "Paste a link" button.
- Settings keeps **Saves as**, **Subtitles** and **Plays everywhere**, and has no Progress
  notification switch. At once stops at 6.
- The Rules page has no on/off switch per rule and no recent-download dots: the engine has no such
  data.
- A live recording's elapsed time counts from when it was queued.
- Windows has no sounds.
- Text selection and IME composition in the fields are not built.

## Build and run

Rust 1.100.1 (Rust 1.97 fails on `gpui-macros` 0.3.0). GPUI is pinned: `gpui = "=0.3.0"`,
`gpui_platform = "=0.3.0"`.

```sh
cd rust
cargo +1.100.1 test -p stash-desktop
cargo +1.100.1 build -p stash-desktop --release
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
cargo +1.100.1 build -p stash-desktop --release
# target\release\stash.exe
```

Cross-building from Linux with `--target x86_64-pc-windows-gnu` (MinGW) compiles the Rust but
stops in `gpui_renderer_d3d11`'s build script: release builds compile the Direct3D shaders with
`fxc.exe`, which only runs on Windows. It works from Linux once `GPUI_SHADERS_DIR` points to the
eight `.cso` files from a Windows build's `gpui_renderer_d3d11` `OUT_DIR`:

```sh
GPUI_SHADERS_DIR=/path/to/cso cargo +1.100.1 build -p stash-desktop --release \
  --target x86_64-pc-windows-gnu
```

### macOS

On a Mac with the Xcode command line tools (`xcode-select --install`) and the Rust 1.100.1
toolchain:

```sh
rustup toolchain install 1.100.1
rustup +1.100.1 target add aarch64-apple-darwin x86_64-apple-darwin
cd rust
cargo +1.100.1 build -p stash-desktop --release --target aarch64-apple-darwin
cargo +1.100.1 build -p stash-desktop --release --target x86_64-apple-darwin
lipo -create -output stash \
  target/aarch64-apple-darwin/release/stash target/x86_64-apple-darwin/release/stash
```

Rendering uses Metal; text uses `font-kit`. Not built here: macOS cannot be cross-built from
Linux (it needs Apple's SDK and Metal shader compiler).

### Licence

The bundled Geist and Geist Mono fonts are under the SIL Open Font License 1.1
(`rust/desktop/assets/fonts/OFL.txt`), and so is Bricolage Grotesque, which is compiled in from
[`web/app/assets/fonts`](../web/app/assets/fonts/OFL-BricolageGrotesque.txt). GPUI is Apache-2.0.
