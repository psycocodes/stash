# Duet handoff: build every Stash client to the locked artifacts

Written 2026-12-20 for Claude Duet. The UI/UX is decided. Your job is to make the real builds match it with the **exact dimensions and the exact look** of the artifacts, wire them to the engine, and hand the owner every build.

Read first: `AGENTS.md`, `README.md`, `docs/DESIGN.md` (locked values and every decision, including the 2026-12-20 section), `docs/RULES.md`, `docs/CLOUD-HANDOFF.md` (the earlier workstreams and branches), `docs/REQUIREMENTS.md`, `docs/CONTEXT.md`.

## 1. Where the designs are

The owner shares these artifacts with you directly. On the owner's machine there are also local copies in `design/artifacts/` (not committed). Each one is the artifact's own `index.html` plus its files, byte-for-byte identical to the live version below (checked by sha256). Open them in a browser with `python3 -m http.server -d design/artifacts` and measure them in devtools. **Use these files as the source of truth for sizes, colours, spacing, type and motion.** The links open only for the owner (Vault and Queue are public); if a link fails, use the local copy.

| Screen | Local copy | Artifact | Version |
| --- | --- | --- | --- |
| Onboarding (4 slides, Done, into Home; phone, landscape, tablet, desktop) | `design/artifacts/onboarding/` | https://claude.ai/artifact/5KqL3U6kWXtvuE3aKUchLT | `1797747869-3dd6` |
| Onboarding background (moodboard wall) | `design/artifacts/onboarding-background/` | https://claude.ai/artifact/ShfyDgXQ5LKytoU9Snc1Bq | `1797716582-c351` |
| Home | `design/artifacts/home/` | https://claude.ai/artifact/NZQKtua47ZTxHenFC9T1Ud | `1797677395-a5d4` |
| Download page | `design/artifacts/download-page/` | https://claude.ai/artifact/2p3AxcfkhKAXFq7ELJwh1g | `1797677397-d6aa` |
| Queue | `design/artifacts/queue/` | https://claude.ai/artifact/9ayz4ELTdrEA9kfn142s2o | `1797654313-318b` |
| Vault | `design/artifacts/vault/` | https://claude.ai/artifact/GP4cStFT5ouoX1eapQsWMw | `1797696699-e937` |
| Settings | `design/artifacts/settings/` | https://claude.ai/artifact/DTu8bSt6VK2em1czQqd2uh | `1797654315-24b5` |
| Share sheet (final screens) | `design/artifacts/share-sheet/` | https://claude.ai/artifact/XGKiuJBte3ncFx8X1nb3ht | `1797460659-6916` |
| Share sheet motion and feedback | `design/artifacts/share-sheet-motion/` | https://claude.ai/artifact/RSyBiYUwUduZpo4qmEZu5x | `1797512861-1fd0` |
| Share sheet landscape | `design/artifacts/share-sheet-landscape/` | https://claude.ai/artifact/SKVdN27nwB329m8dxhgQYv | `1797500196-1d2c` |
| App logo (Circle, Square, Squircle, Bare, full) | `design/artifacts/logo/` | (owner's logo pack) | — |

Reference only (not a spec): Stash: Flows shows how screens connect, but it drifted from the per-screen artifacts. Build each screen from its own artifact (https://claude.ai/artifact/4Burswx66YXhNZLZiux71W). Logo loading animation: https://claude.ai/artifact/7JGcMiC14gUkFULhaEiZ6d (owner-only, no local copy; check it with the owner before you use it).

**Images named `rick.jpg`, `keep.jpg`, `reel.jpg`, `together.jpg` and `whenever.jpg` are stand-ins.** Never ship them. App builds show real media or a genuine empty state.

### Onboarding: the owner's final picks (also in the artifact's "Locked spec" line)

- **Background and icon.** Wall version c with the grid backdrop at 65% brightness. The edge vignette is 90 / 70 / 50 on slides 1–3, softness 45. Disc on for slides 2 and later, drop shadow off, edge blur off, text patches on.
- **Slide behaviour.** The icon is the button on slide 1 only ("Get Started", 17 px), and icon taps on slides 2–3 are off. The run-down plays at 100%.
- **Controls.** Actions use the white button. Indicator: Bar. Folder: Pair. Glyph row: Chips, which show a ✓ once granted.
- **Done and layouts.** Done uses Settle. Landscape uses A · Centred. Tablet and desktop use a centred stack capped at 420 px. **Home shows only Home on every size.** The list + detail and two-pane rules are for list screens (Queue, Vault), never Home.
- **Name.** The app name is lowercase **stash** everywhere.

## 2. What to build

Each client follows the artifacts and `docs/DESIGN.md`. Derive the platforms that have no artifact of their own (desktop, web app, extension) from the same tokens, components and wide layouts. Don't invent a new look.

1. **Engine.** Make the engine edits the clients need: job events, progress, cancel and retry, Vault listing, and the folder choice. Keep extraction deterministic. Any model output becomes validated typed actions, never raw yt-dlp flags. Keep the engine tests passing: `cargo test --manifest-path rust/Cargo.toml`.
2. **Android** (`app/`, Kotlin + JNI):
   - all screens above, including onboarding, the share sheet, and the landscape and tablet layouts;
   - an APK that installs and runs on arm64;
   - validate with `./gradlew :app:assembleDebug` plus the tests.
3. **CLI** (`rust/cli`): keep the existing invocations working. Build release binaries for Linux, and for Windows and macOS where the toolchain allows.
4. **Desktop app.** Continue the GPUI work on `origin/cloud/desktop-gpui` (see `docs/CLOUD-HANDOFF.md` §2). It runs the engine in process and uses the desktop frame of the onboarding plus the wide layouts. Build for Linux and Windows, and for macOS if possible. macOS normally needs a Mac or a macOS runner; if you can't build it, say so and give the exact command for the owner.
5. **Web app.** A static build with the same look. Media processing stays on a device the user owns, so the web app talks to the user's own Stash host (`download serve`, localhost by default; it lives in `rust/cli/src/serve.rs` on `origin/cloud/cli-ios-shortcut` and `origin/cloud/result-cli-ios`, not on `main` yet; see `docs/CLOUD-HANDOFF.md` §3). It never talks to a third-party server.
6. **Browser extension** (Chromium and Firefox, MV3). It sends the current page or link to the user's own Stash host or desktop app, with the share-sheet look in its popup. The packaging route (native messaging versus localhost) is open: pick the simplest one that works, and record the choice.

## 3. Rules

- Keep credentials, cookies, tokens, signing keys, local SDK paths, model weights and build outputs out of Git. The repository stays private. Stage files with explicit paths.
- Motion is quiet and explained: transform and opacity only (canvas drawing is allowed), no flying, and nothing under reduced motion. The one allowed bounce is the onboarding arrow's turn on slide 2.
- Dots are plain. The bolt means "Do it now" and is used for nothing else.
- Don't run the emulator and Gradle at the same time. Commit and push only as section 4 says.
- Claims about download reliability, native runtime compatibility, muxing or model performance need real-device evidence. Say what wasn't tested.

## 4. Git

- Commit as the owner, using the GitHub account and git identity this repository is already set up with (`psycocodes/download`). Don't add another author or a co-author.
- Work on a new branch (for example `duet/builds`) and push that branch to `origin`. **Do not open a pull request.** Don't push to `main` and don't merge.
- Stage files with explicit paths. Never commit build outputs, keys or secrets.

## 5. Hand back: "gift" the owner every build

When you're done, put every build in one folder outside Git (for example `~/stash-builds/<date>/`) and send the owner one summary listing:

| Build | Expected file |
| --- | --- |
| Android | `stash-<ver>-arm64.apk` (debug-signed unless the owner gives a key) |
| CLI | `download` for Linux x86_64; `.exe` for Windows; a macOS binary if built |
| Desktop | Linux (AppImage or tarball), Windows (`.exe` or `.msi`), macOS (`.app`/`.dmg`) if possible |
| Web app | `stash-web-<ver>.zip` (static files) plus how to point it at the host |
| Browser extension | `stash-extension-chromium-<ver>.zip` and `stash-extension-firefox-<ver>.zip` |

For each build, give the path, its size, a sha256, the exact command that produced it, what you verified (tests, screenshots against the artifact at the same size), and what you could not build or check, with the reason.
