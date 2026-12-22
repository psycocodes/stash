# Stash design: locked decisions

Status: **design locked, not implemented.** These are decisions made on claude.ai artifacts (phone mockups) up to 2026-12-19. The app does not match them yet. Each screen's artifact is the visual source of truth; this file records the values an implementer needs and where to look.

## Source artifacts

| Screen | Artifact | Locked version |
| --- | --- | --- |
| Vault | https://claude.ai/artifact/GP4cStFT5ouoX1eapQsWMw | `1797684718-0b96` |
| Download page | https://claude.ai/artifact/2p3AxcfkhKAXFq7ELJwh1g | `1797677397-d6aa` |
| Home | https://claude.ai/artifact/NZQKtua47ZTxHenFC9T1Ud | `1797677395-a5d4` |
| Queue | https://claude.ai/artifact/9ayz4ELTdrEA9kfn142s2o | `1797654313-318b` |
| Settings | https://claude.ai/artifact/DTu8bSt6VK2em1czQqd2uh | `1797654315-24b5` |
| Share sheet | https://claude.ai/artifact/XGKiuJBte3ncFx8X1nb3ht (motion: RSyBiYUwUduZpo4qmEZu5x, landscape: SKVdN27nwB329m8dxhgQYv) | decided 2026-12-17 |

Only the owner can open the private links (everything except Vault and Queue). Older rounds are in each artifact's version history.

## Shared tokens

- Background `#0b0b0b`; phone surface `#0e0e0e`; raised surfaces `#141414` to `#1b1b1b`; hairlines `#262626` or `#ffffff12`.
- Text: `#F2F2F0` primary, `#b4b4b0` secondary, `#7f7f7f` tertiary.
- Type: Geist (UI) and Geist Mono (labels, sizes, counts).
- Easing: `cubic-bezier(.2,.8,.2,1)` for anything that enters; `cubic-bezier(.4,0,1,1)` for anything that leaves.
- Icons: thin line icons, stroke about 1.3 to 2 on a 24 grid, in the type colour.
- Type colours: video `#ff6b5e`, audio `#5fd39a`, photo `#7fa8ff`, GIF `#ffc466`, playlist `#b08cff`, captions `#d8d2c4`.
- Dots are plain: one size, one colour, at most a slow drift. No halftone pictures.
- The **bolt means Do it now** and is never used for anything else.

## Motion rules

- Quiet and explained. No bounce, no flying, no drop-into-folder finishes. Each motion has a caption in the design that says what is happening.
- Animate transform and opacity only. Never animate gradients, blur radius or layout per frame; that made the Vault choppy.
- Every animation is off under reduced motion.

## Vault (final)

- **Folder:** classic folder shape; solid dark front (`rgba(28,28,28,1)`) starting at 28% of the height; tab step 19%, tab width 70%; corners 30 (front radius 18 at 155 px width); lean 1° (`rotateX(-1deg)`); no outline and no edge light.
- **Sleeve (the card behind the front):** flush. It is the front's width and ends 10 px inside the front's top, so no edge or light shows at the sides or bottom.
- **Label (Album):** name 12.5 semibold top left, kind under it, count big (20) bottom left with "items", size bottom right in mono.
- **Colour:** Poster gradient set (six palettes, one per folder), grain 80% (fractal noise, overlay), flow 3×, saturation 105%, no body light and no sleeve light. Flow is a transform: the blurred gradient layer turns 0 to 60°, scales 1 to 1.16 and drifts a few percent over 16 s ÷ 3, back and forth.
- **Files:** Line card at folder size. Dark card `#1d1d1d` to `#161616`, inner hairline and top highlight, a 2 px bar in the type colour along the top, labelled like the folders: name and kind top left, size big bottom left, line icon top right, extension bottom right in the type colour. A real thumbnail replaces the card art when one exists. Mock thumbnails are never shipped.
- **Layout:** 2 columns, 27 px side margin, 21 px extra top and bottom, 23 px gap.
- **Rules:** a folder's rule comes from its name (a site name such as YouTube gives `youtube.com`; a type word such as Music gives audio), or is set by hand. A rule set by hand stays when the folder is renamed. Folders with a rule show a pill at the top right of the front: the Auto arrows icon and what the folder pulls in (`youtube`, `audio`).
- **Hold a folder (480 ms):** the front stays swung open above a dim and a menu pops in: Add rule / Edit rule, Rename, Colour. The rule sheet offers From a site (field plus common sites), By type (video, audio, photo, GIF, playlist, caption) or No rule, and shows the result in a sentence.
- **New folder (+):** a sheet with a preview, NAME, RULE (read from the name, with how it can change) and COLOUR. Colour is Random by default, From a file (the app reads the thumbnail's colours, for example with Android Palette), or Pick from the Poster, Mist, Muted, Deep and Tinted sets.
- **Motion:**
  - Appear: each folder rises 12 px and fades in, 500 ms, 50 ms apart.
  - Open: the folder page slides in 28 px from the right with a fade, 340 ms; back slides out, 260 ms.
  - Press: the front swings open 16° on its bottom edge (perspective 420 px) and the card rises 4 px, 350 ms. This is the glass-round flap.
  - Menu: opacity plus scale .96 to 1, 240 ms. Sheets: dim fades in 220 ms, sheet rises 340 ms, only when opened.

## Download page

- Result is the **Notched ticket**, centred, resting at **−1.5°**, appearing softly each time it opens: 550 ms, from 18 px lower and 1° less tilt; its text follows, then the tiles (450 ms, 8 px rise).
- Four square, uniform icon tiles under the ticket (Open hands the file to the phone's default app).
- Picture: full frame. The backdrop is the plain dot grid, faint and still. Dot values "Yours": size 1.15, gap 20, strength .07.
- Every page slides in. Video: Ripple ring, Still ball, Settle finish. Playlist: dots plus a total ring, Still ball, Settle finish. Live: Clock, Moon, Tape stops. Failing: one shake, then the note slides up. Retry: Glow back, a plain red-to-white fade. The five stages are a centred timeline.

## Home

- Bloom start (plays once) and Ripple idle (loops, eased in, faint, centred on the arrow), Halo, Android teal (`on 150,242,228`, `f 26,150,138`, accent `#9FF0E4`). On Android 12 and newer the phone's Material colour takes teal's place (`system_accent1_200` lit, `system_accent1_500` at rest); teal is the default everywhere else.
- The Stash mark (arrow into tray) is centred on an odd-column dot grid.
- Spacing "Yours": halo −72, words 10, above 18, dock 106. Paste examples are always shown.

## Queue

- Spotlight stays put; Long tail progress; Steps down finish; Push in for Do it now. Do it now holds all other running downloads (a live recording keeps going).
- Slim bar shows all running downloads: at most two balls, then a +N ball. Edge closes is the finish. Finished rows stay until cleared.

## Settings

- Grouped cards with a stepper. Downloads at once: user's choice, default 3. Base folder defaults to Downloads/Stash and can be changed; rules apply inside it.
- Tab bar is a pill toggle in its row: Floating island or Flush. Also Notifications, background and battery, storage, updates.

## Share sheet

Recorded in the project memory and the artifacts above: one big folder-tab card per link, every button a form of "Stash" (Stash video, Stash 24 videos, Record live), Notify me / Stash anyway after 2 s of loading, format row Default / Best / Smallest / Audio, back always goes one level, 480 ms halftone bloom from loading to loaded. Implementation started on branch `t3/noir-share-sheet`.

## What remains

Design, still open:

1. Share sheet: the in-app progress bar, the notification bar style, and where the picture sits in the notification.
2. Vault states: empty Vault, empty folder, folder with only subfolders, very long names, many folders (scrolling header).
3. Vault actions: the file viewer, the file menu (share, move, delete), multi-select, moving files between folders, making a subfolder inside a folder.
4. Search and the sort/organise button in the Vault header: they appear in the design but have no screens.
5. Rule conflicts: which folder wins when two rules match, and what a file does when its rule's folder is deleted.
6. First run: storage and notification permissions, choosing the base folder.
7. Landscape and tablet layouts. Decided 2026-12-19: Queue, Download page, Vault and Settings take the obvious wide layouts of their own artifacts, and the build follows those per-screen artifacts, not the combined "Stash: Flows" artifact (https://claude.ai/artifact/4Burswx66YXhNZLZiux71W, which only strings the screens together). Home's wide layout is still open.
8. Accessibility pass: contrast of tertiary text on dark cards, TalkBack labels for badges and pills, 48 dp touch targets, reduced motion.

Build:

9. Turn the tokens above into the app's theme, then build Home, Queue, Download page, Vault and Settings in the Android app to match the artifacts.
10. Engine and app support for folder rules (site and type matching, rules set by hand, renames) and for colours read from thumbnails.
11. Default Line card art for files without a thumbnail.
12. Real-device checks: smoothness of the Vault gradients and grain, the hold gesture versus scrolling, and battery while flowing gradients are on screen.

## Android decisions, 2026-12-19

These decisions supersede earlier open entries. Artifact updates and native implementation are pending.

- **Launcher and splash.** Use the existing dotted-matrix download arrow as the adaptive icon artwork. The launcher supplies its mask, including circle or squircle. Android 12+ supports a custom splash icon through the SplashScreen API. Use the dotted mark there and let the Home Bloom play after the system splash. Each setup step gets a small illustration. The owner is making the landing page and will supply empty-state artwork.
- **Vault.** Put Move/Paste in a bottom bar that follows the selection as the user browses. Delete offers Undo. Folder deletion explicitly offers keeping contents in the parent or deleting everything inside. Use full-screen search with filters and remember sort per folder. See [Vault folder rules](RULES.md).
- **Home.** Read clipboard on entry when Android permits it. The system clipboard notice is accepted. Wide layouts remain open. Compare a centred halo with a constrained Paste column, a side-by-side halo and Paste column, and a bottom-docked Paste panel that leaves the halo centred. Use each other screen's own artifact for wide layouts.
- **Share and setup.** Before setup, the popsheet shows “Welcome to Stash” and “Set it up.” Open onboarding carrying the original shared URLs, preserve them through recreation, then return to the review step with the same links. Default settings apply until changed. Shared text can already contain multiple URLs. The proposed review uses the existing card deck and checked list, with the Stash button showing the selected count. Queue only after confirmation. Keep the battery prompt optional.
- **Notifications.** Keep the current status icon. Show one summary with a hairline and marble artwork where Android supports it. Pause and Cancel act on the summary's full set of eligible downloads. Validate Android rendering and action behavior on a device.
- **Theme and feedback.** Dark first, light later. On supported devices, wallpaper colours tint accent elements. Keep the existing accent as fallback. Defer the tertiary-contrast choice. Provide haptic feedback for holds and key actions under the feedback setting.
- **Language.** English initially, with externalized strings and start/end alignment for RTL. Mirror directional navigation while keeping the download arrow and numeric values in their natural direction.

## Lab findings (Stash: Flows lab, 2026-12-19)

- **Move (decided: bottom bar).** Move cuts. A bottom bar, "N items to move · Cancel · Paste here", follows you into folders. Paste is disabled in the source folder ("already here") and inside a folder being moved ("can't go inside itself").
- **Multi-select header.** ✕, "N selected", Select all, then Move, Share and Delete. Delete has Undo (decided). The lab's delete still opens a confirm sheet with no Undo yet.
- **Search (proposal).** Full-screen, with filter chips (All, Folders, Video, Audio, Photo, GIF), the folder path under each result, recent searches and a no-results state.
- **Sort (decided: context menu, remembered).** Newest, Oldest, Name A–Z, Largest, Type, with a Folders first toggle. The lab keeps one choice for all folders, while the Android decisions say per folder; pick one.
- **Rule engine.** See [RULES.md](RULES.md). The lab has a rule tester and 10 self-checks, shown as "n/10 pass".
- **Permissions (proposal).** Notifications: not asked, allowed, denied. Save folder: Downloads/Stash, own folder, access lost. The first Stash tap asks for notifications; when denied, the share sheet says progress shows only in the Queue; when folder access is lost, the download goes to Downloads/Stash this time.
- **First launch (decided 2026-12-19, 4 screens).** "Stash away the internet" (Get started →); "Know about your downloads" (Turn on notifications →, small underlined skip); "Where to save?" (Downloads/Stash pill, Choose →, Keep Downloads/Stash); "All set", then into the app. "All set" is a brief, plain ✓.
- **Share before setup (decided).** The sheet shows "Welcome to Stash · Set it up →"; after setup it returns to the share with the same link. A small "Stash" chip rises to the status bar after Stash only when notifications are on. Look (decided 2026-12-19): the slim sheet that grows from the bottom. A valid link shows a halftone thumbnail (the one exception to "no halftone"), title, site and "Set it up →"; an invalid link shows "Can't stash this link", the reason, the link, and Close.
- **Wide layouts (proposal).** Landscape: navigation rail, 4 columns. Tablet: folder-tree sidebar, 4 columns, sheets centred at 480 px. The build follows each screen's own artifact.
- **Accessibility tools (proposal).** Reduced motion, large text (×1.25), a 44–48 px target overlay, a screen-reader label overlay, and a contrast table. #7f7f7f on #1c1c1c is 4.3:1 and fails AA for small text; #8f8f8a is 5.2:1 and passes. Contrast choice deferred.
- **Artwork.** Empty Vault: the owner's sad-box line drawing (in the Vault artifact). Empty Queue: the owner's magnifier with a dashed trail, not placed yet; the lab still shows the dotted mark.

## Locked decisions (2026-12-20)

No new onboarding artifact. These go into the Android build as written; the onboarding flow is next.

- **Share popup, checking state (decided).** The whole sheet is a pulsing, blinking skeleton: a ball placeholder where the thumbnail goes, plus bars for the text. No shimmer sweep and no frosted halftone while checking.
- **Share popup, valid state (decided).** The thumbnail is a ball (the marble look). With more than one item, a second ball sits beside the first, +1 ball beside if there are more, and the text follows the same rule (title, then "+N more" beside it).
- **Share popup, invalid state (decided).** Unchanged apart from the icon: the attachment icon becomes a ball. Still "Can't stash this link", the reason, the link, and Close.
- **Wide layouts (decided).** Landscape phone: two panes (list on one side, the detail or Spotlight on the other). Tablet: list and detail.
- **Onboarding (pending).** The owner will describe a new onboarding idea before it is locked. Until then the four-screen flow above still holds.
- **App name is lowercase (decided).** Write it as "stash" everywhere in the app (onboarding, Home, sheets, notifications).
- **Onboarding v2 (in design).** The background is the F07 moodboard wall: windows of looping pixel art, dimmed, under a black radial vignette that grows at each step. It is not tappable. Steps: (1) the arrow icon points right, with "Get Started"; (2) the icon turns to point down with an elastic bounce (a chosen exception to the no-bounce rule), then "stash", the permission glyphs (Notifications, Storage), "Grant Permissions" and a plain "skip for now"; (3) choose a folder ("default: Downloads/Stash", a filled "default folder" button and an outlined "choose folder" button), with the arrow lifted to the height of Home's stash field; (4) a seamless move into Home, where the arrow turns teal.
- **Onboarding background (decided 2026-12-20).** Version c of the "stash: Onboarding background" artifact (slower artworks, gentle sway of the whole grid). It has a grid backdrop behind the tiles and the artworks at 65% brightness. The edge vignette (dark edges, clear centre) uses scales 0.9, 0.7 and 0.5 for onboarding steps 1, 2 and 3 (lab steps 4, 6 and 8). The dark patch behind the arrow is the icon's own drop shadow, not the vignette.
- **Onboarding v2 (approved 2026-12-20, pending final option picks).** "stash: Onboarding v2" (https://claude.ai/artifact/5KqL3U6kWXtvuE3aKUchLT).
  - **Icon:** the logo disc is the button on slide 1 only. From slide 2 on it shows status and does not respond to taps.
  - **Arrow:** Home's rounded-square arrow, with a looping run-down: the head is brighter and scales to 1.15×, with a short trail.
  - **Defaults:** Icon + label, Bar indicator, Pair folder choice, Chips (with a ✓ once granted). Drop shadow off.
  - **Done animation:** not yet chosen from Settle, Exhale, Dissolve and Previous (Bloom).
  - **Wide screens:** landscape uses two columns (icon on the left, actions on the right). Tablet and desktop use a centred stack capped at 420 px. Home follows the wide-layout rules.
- **Onboarding final picks (locked 2026-12-20, artifact version `1797747869-3dd6`).**
  - **Background:** wall version c with the grid backdrop, artworks at 65%, vignette 90/70/50, softness 45.
  - **Icon:** disc on for slides 2+, drop shadow off, edge blur off, text patches on. The icon is tappable on slide 1 only. Run-down speed 100%, Get Started 17 px.
  - **Options:** Actions = White button, Indicator = Bar, Folder = Pair, Glyphs = Chips (✓ once granted), Done = Settle.
  - **Landscape:** A · Centred. Home shows only Home on every size.
  - **Build handoff:** see `docs/DUET-HANDOFF.md`. Local artifact copies are in `design/artifacts/`.
