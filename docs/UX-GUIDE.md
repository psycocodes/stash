# UX guide

Written 22 December 2026 for the four agents building stash: Android and web app, desktop, CLI, browser extension.
[BUILD-REQUIREMENTS.md](BUILD-REQUIREMENTS.md) is final and wins wherever the two differ. This guide only fills in what it
leaves open. Nothing here is built yet, and nothing has been tried on a device.

- **Sizes** are CSS px (dp on Android, logical px on desktop). `W` and `H` are the window's width and height.
- **Enter** easing is `cubic-bezier(.2,.8,.2,1)`. **Leave** easing is `cubic-bezier(.4,0,1,1)`.
- **Still** means the system's reduced motion setting or the "Less motion" switch is on. Either one is enough.
- **Check** lines are things to test.

## 1. Tablet (N4)

Pick one class from the window, not the device. Test the rows from the top. The first match wins.

| Class | When | In short |
| --- | --- | --- |
| **short** | `W > H`, `W >= 600`, `H < 520` | The phone's landscape decisions, unchanged, at any width |
| **phone** | `W < 600` | The phone's portrait decisions |
| **medium** | `W` 600 to 839 | Phone pages, one at a time, with set widths |
| **wide** | `W >= 840` | The desktop decisions: rail, list with its page beside it |

- Measure `H` without the keyboard. Opening the keyboard must never change the class.
- The rail shows in **short**, in **wide**, and in **medium** when `W > H`. Otherwise the nav bar shows.
- `C` is the content width: `W` less 72 with the rail (8 + 56 + 8, plus the left safe inset), or `W` with the bar.

| Screen | Medium | Wide |
| --- | --- | --- |
| **Nav** | Bar: the picked bar (floating or flush). Floating is 89% of `W` but at most 420, centred. Rail: 56 by 212, 8 from the left, centred, 48 by 48 targets | Rail, the same. No hover on touch, so the name shows only while pressing or dragging |
| **Onboarding, `W <= H`** | Phone portrait page, every size times 1.25, words at most 420 wide, centred | Same |
| **Onboarding, `W > H`** | Phone landscape sizes times `min(1.45, W / 812)`. The arrow slides left and does not turn | Same. At 1280 it equals the desktop |
| **Home** | Arrow 125%, resting dots reach 215. Bar at the bottom, 61 high, `min(560, C - 48)` wide, centred in `C`, same gap to the nav bar as on the phone | Arrow 150%, dots reach 260, bar 61 high, `min(620, C - 108)` wide, 44 from the bottom |
| **Home preview** | Sheet above the bar, as wide as the bar | The desktop's card, 12 above the bar, picture 128 by 72 |
| **Queue, `C < 680`** | One column, `min(620, C - 48)` wide, centred. Phone sizes. Slim bar on scroll | n/a |
| **Queue, `C >= 680`** | The landscape phone's layout: Spotlight and lanes 290 wide, gap 26, list beside it, side 20. Only the list scrolls | List and page side by side. List 340 wide for `W` 840 to 979, 400 from 980 |
| **Download page** | Its own page, one column 410 wide, centred, phone gaps | In the right side: `min(410, pane - 40)` wide, gaps 85%. No back button |
| **Vault** | One pane, side 24, gap 12, as many equal columns as fit at 160 or more | Root on the left (340, or 420 from 980) with 2 columns. Open folder on the right, columns of 160 or more |
| **Rules, Settings** | One column `min(620, C - 40)`, centred. The header lines up with it | Same |
| **Sheets, with the bar** | Rise from the bottom, at most 480 wide, centred, corners 30 on top | n/a |
| **Sheets, with the rail** | Dialog in the middle: 460 wide, corners 26, at most 92% of `H`, scrolls inside | Same |
| **Hold menu** | Stays next to the thing held | Same. Right click opens it too |

In **short**, sheets stay sheets: 460 wide, centred, at most 92% of `H`, scrolling inside.

**Right side of a split.** Background `#121212`, top left corner 22, no line between the sides. The Queue opens on the lead
download, then the next waiting one, then the newest finished one. The Vault opens on nothing: "Pick a folder to see it here."
in `#8c8c89`. When the Queue or the Vault is empty there is no split: its glyph sits in the middle of `C`.

**Folding, turning and split screen**

| Change | What stays |
| --- | --- |
| Wide to medium | If the person opened the page themselves, it stays open and Back returns to the list. If it was opened by default, the list shows |
| Medium to wide | The open page moves to the right side and its row is marked in the list |
| Any | Text in the bar, the links found in it, an open sheet or dialog and what is typed in it, onboarding step, chosen folder, sort, search text |
| Scroll | Keep the first visible row, not the pixel offset. It must still be the first visible row afterwards |

The layout switches at once, with no motion. In onboarding, the arrow jumps to its new place and direction.

**Check:** 600x960, 720x1280, 800x1280, 840x1180, 1024x600, 1280x800, 915x412 and 673x841 each match the tables. At 800x1280 with
the keyboard open, the class is still medium. Resize 839 to 840 and back ten times with a link typed and a row scrolled to: both stay.

## 2. Several links (N3) and playlists (N2)

### Home bar

| In the bar | Bar shows | Button | On press |
| --- | --- | --- | --- |
| Nothing, nothing copied | "Paste a link" | `stash` | Focus the field. No message |
| Nothing, one link copied | the copied link in its chip | `stash` | stash it |
| Nothing, several copied | chip "4 copied links" | `stash 4 links` | stash them all |
| One link | the link | `stash` | stash it |
| Several links | chip "4 links" with a small x that clears it | `stash 4 links` | stash them all |
| Text with no link | the text | `stash` | "There is no link in that text." The text stays |

- Get the count from `links(text)`. Same link twice counts once, and nobody is told.
- **Read the paste event's text yourself.** A one-line `<input>` drops line breaks, which joins links on separate lines into one broken link. Give the raw text to `links`, then show the chip.
- The button is a pill, 44 high, padding 0 18. It grows to fit the text and the field gives way. On 320 wide it still reads "stash 4 links" in full. From 100 links it reads "stash 100 links". No "99+".
- While waiting for the answer the button is dimmed to 50% and cannot be pressed twice. Its words do not change.

### Preview

| Links | Preview shows |
| --- | --- |
| One | Picture if known, title or address, "youtube.com, goes to YouTube" |
| Several | "4 links", then one 44 high row per link: site, then the address cut at the end. Four and a half rows, then it scrolls. Nothing to tick. To drop one, clear and paste again |
| `watch?v=...&list=...` | As one link, plus a two-part choice: **Just this video** (chosen) and **Whole playlist** |
| A plain playlist link | As one link, with "Playlist" before the site |

The choice is 40 high, corners 20, on `#232323`, the chosen half `#343434`. It sends `playlist: false` or `playlist: true`.
With several links there is no choice: each link does what it says, and a `watch?v=...&list=...` link gets just the video.

### After pressing

Clear the bar, open the Queue, rows arrive one after the other ([section 3](#3-desktop-motion-n7), same values on phones).
No message when everything was taken. The rows say it.

- **One skipped:** a note at the top of the Queue list, "1 link skipped: example.com/page is not supported."
- **Several:** "3 links skipped. stash does not support them:", then up to 3 addresses, one per line, then "and 5 more", which opens the full list.
- **All skipped:** stay on Home and keep the text. By the bar: "stash does not support this link." or "stash does not support these links."

The note is plain `#b4b4b0` text, 13, with a 44 by 44 x to close it. It stays until closed or until the next stash. A toast is
too short to read an address from.

### Playlist row

One row for the whole playlist. Its items never appear as their own Queue rows. Thumbnail from the first item. Numbers come
from `items`. A playlist counts as **one** in "3 downloading".

| State | Line under the title | Number | Action |
| --- | --- | --- | --- |
| Reading it | "Reading the playlist" | none | Pause |
| Waiting | "Waiting, 40 items" | none | Do it now |
| Running | speed, size, folder | "12/40" | Pause |
| Running, some failed | "2 failed so far" in place of the size | "12/40" | Pause |
| Paused | "Paused" | "12/40" | Resume |
| Finished | folder, size | "40 saved" | none |
| Finished, some failed (in **Needs you**) | "38 of 40 saved, 2 failed" | none | Retry |
| Nothing saved (in **Needs you**) | "None of the 40 could be saved" | none | Retry |
| Empty (`empty`) | "Nothing to save in this playlist" | none | Remove |

- In the Spotlight the small word over the number is "SAVED". The dotted edge follows `(saved + failed) / total`.
- Pause and Resume act on every unfinished item. **Retry** runs only the failed ones. **Remove** takes the row and unfinished items away and leaves saved files alone. Any failed item sends the row to Needs you, whatever `state` says.

**Its Download page** keeps the dots with the ring around them. Under the title: "youtube.com, playlist, 40 items". Big number "12/40", caption
"3 downloading" or "3 downloading, 2 failed". Strip: Speed, Left (time), Size. Then the items, rows 48 high: number, title, and "Saved", "37%",
"Waiting" or the short reason from [section 7](#7-errors-and-empty-states), failed ones first once it is finished. Finished with failures:
"38 of 40 saved" and one button, "Retry the 2 that failed". Finished clean: the ticket, with "40 items, 1.4 GB" as its Size.

### Messages

| When | Words | Tap |
| --- | --- | --- |
| One finished | the title, then "Saved to YouTube" | its result |
| Several finished | "3 saved", then the first title and "and 2 more" | the first one |
| Playlist finished | "Road trip", then "40 saved to Road trip" | the playlist's page |
| Playlist, some failed | "Road trip", then "38 of 40 saved, 2 failed" | the playlist's page |
| One failed | the title, then the row line from section 7 | its page |
| Several failed | "3 need you" | the Queue, at Needs you |

**Check:** paste two YouTube links on separate lines, one twice, plus `ftp://x/y`: button says "stash 2 links". A 40 item playlist with 2
bad items ends in Needs you, Retry starts exactly 2, and the badge counted it as 1 throughout.

## 3. Desktop motion (N7)

Values are from the desktop artifact's code, except the one marked *new*. If GPUI cannot scale an element, leave the scale out. Opacity and
position carry the movement.

| Movement | Property | Time and easing | Still |
| --- | --- | --- | --- |
| Page change by click or key | new page opacity 0 to 1, old one gone at once | 200 ms, ease-out | the same fade |
| Rail: pill | y follows its target | rate 16.5 | jumps |
| Rail: pill stretch | width `1 - .16s`, height `1 + .42s`, both times `1 - .1p` | see below | none |
| Rail: name chip in and out | opacity, x -14 to 0, scale .7 to 1 | rate 14.9 | jumps |
| Rail: name chip y | follows the hovered tab, or the pill in a drag | rate 13.4 | jumps |
| Rail drag: page and big icons | page opacity 1 to .06, nearest icon to 1, icons 130 apart | rate 13.4 | page fades, no icons |
| Row arrives from Home. Several: each 50 ms later, at most 6 steps | opacity 0 to 1, x -28 to 0 | 480 ms, enter | in place |
| "Do it now": lead card | opacity 0 to 1, y -12 to 0 | 420 ms, enter | in place |
| "Do it now": lanes below | opacity .4 to 1, y -10 to 0 | 380 ms, enter, after 60 + 50 each | in place |
| Lead finishes | edge opacity 1, .55, 1 and "Saved" | 700 ms ease-in-out, wait until 1100 | "Saved" for 1100 ms |
| Lead leaves, next one shows | opacity to 0, y to 6, then the next fades in | 300 ms leave, then 260 ms ease-out | swaps |
| Finished row folds away | height to 0 and opacity to 0 together *(easing is new)* | 560 ms, enter | gone at once |
| Progress fill, slim bar | width; opacity and y -8 to 0 | 400 ms; 220 and 300 ms, enter | set |
| Dialog opens | veil opacity 220 ms. Box opacity 0 to 1, y 16 to 0 | 380 ms, enter | shows |
| Dialog closes | veil 200 ms. Box the same way back | 260 ms, leave | gone |
| Right-click menu | opacity 0 to 1, scale .96 to 1 | 240 ms, enter | shows |
| List to page, one pane | page opacity 0 to 1, x 28 to 0 | 340 ms, enter | swaps |
| Page back to list | list opacity 0 to 1, x -28 to 0 | 260 ms, leave | swaps |
| List to page, side by side | nothing moves, the right side swaps | 0 | same |
| Vault folders appear | opacity 0 to 1, y 12 to 0, each 50 ms later, at most 6 steps | 500 ms, enter | in place |
| After onboarding: Home's bar, then the rail | opacity 0 to 1, bar y 16 to 0, rail x -30 to 0 | 560 ms, enter, after 560 and 600 | in place |

**Rates.** The artifact moves a share of the gap each frame, which runs double speed at 120 Hz. Use time instead:
`value += (target - value) * (1 - exp(-rate * dt))`, `dt` in seconds. At 60 fps this gives the artifact's numbers.
For the stretch, `s = clamp(v / 12, 0, 1)` with `v` the pill's speed in tabs per second, smoothed at rate 41.6. `p` goes to 1
while pressed at rate 17.3. A drag starts after 5 px. Tabs are 52 apart. A cancelled drag returns to the open tab.

**Ripple.** The arrow's light laps in 2.222 s and reaches the tip at 0.667 s. A wave leaves every 2 laps and lives 3.8 s. With
`k` from 0 to 1 over its life and `sm` the smoothstep in BUILD-REQUIREMENTS:

- distance from the arrow `at = 460 * (1 - (1 - k)^1.6)`
- strength `amp = 0.47 * sm(0, .12, k) * (1 - k)^1.3`
- light on a dot at distance `d`: `amp * exp(-(d - at)^2 / (2 * e^2))`, with `e = 52` in front of the wave and `78` behind it
- dot radius `1.5 * (1 + 0.5 * light)`, resting opacity `0.10`
- Still: no waves, every arrow square lit, dots at rest 40%, one drawing and then no more

**Frames.** Only ask for frames while something moves. Home, a running lead card and the two empty glyphs are the only things
that keep going. Stop them when the window is minimised or covered. Interrupting a motion starts the next from where it is.

**Check:** `Less motion` on: record 10 s of clicking around, and nothing changes place or size over time. Off: 60 fps
on a rail drag at 1280x800. On a 120 Hz screen, tab 1 to tab 4 takes as long as at 60 Hz.

## 4. CLI (N6)

The command stays `stash`. The app's name and arrow are **stash**. [CLI-SCREENS.md](CLI-SCREENS.md) still holds for stdout,
exit codes, `--json` and the braille bar. This section changes only what a person sees in a terminal.

### Name and arrow

Large, 62 wide with its margin, 6 lines. Arrow squares are `▇▇`, so a hairline shows between them:

```text
      ▇▇                    ██                        ██
      ▇▇                    ██                        ██
      ▇▇        ▄███████  ██████  ▄███████  ▄███████  ███████▄
  ▇▇  ▇▇  ▇▇    ██▄▄▄▄▄     ██    ██    ██  ██▄▄▄▄▄   ██    ██
    ▇▇▇▇▇▇       ▀▀▀▀▀██    ██    ██    ██   ▀▀▀▀▀██  ██    ██
      ▇▇        ███████▀    ▀███  ▀███████  ███████▀  ██    ██
```

Small, 33 wide, 3 lines:

```text
    █           █            █
  ▄ █ ▄   ▄█▀▀ ▀█▀ ▄▀▀█ ▄█▀▀ █▀▀▄
   ▀█▀    ▄▄█▀  █▄ ▀▄▄█ ▄▄█▀ █  █
```

Without UTF-8, both sizes become the plain word `stash`.

| Where | Size |
| --- | --- |
| `stash help` in a terminal 64 or wider | large |
| `stash` with no words, `stash serve`, or help from 36 to 63 wide | small |
| Everything else, narrower, or not a terminal | none |

Never animate it. It prints once, with an empty line above and below. The arrow is the accent colour. Its top square and its two
side squares are accent and dim, as in the logo. The name is the terminal's own text colour, never a fixed white.

### Colour

| Role | Truecolor | 256 | 16 | Used for |
| --- | --- | --- | --- | --- |
| Text | terminal's own | same | same | titles, paths, saved marks |
| Strong | bold | bold | bold | help headings, one title per screen |
| Quiet | dim (`2`) | dim | dim | sizes, speeds, sites, hints, bar track |
| Accent | `38;2;26;150;138` | `38;5;30` | `36` | the arrow and the `›` prompt, nothing else |
| Alert | `38;2;229;72;77` | `38;5;167` | `31` | `✕`, "failed", `● live` |

- The accent is the app's deeper teal because `#96f2e4` cannot be read on a white terminal. Never set a background.
- Truecolor if `COLORTERM` is `truecolor` or `24bit`. 256 if `TERM` contains `256color`. Otherwise 16.
- No colour if `NO_COLOR` is set and not empty, `TERM=dumb`, or the stream being written is not a terminal. Decide for stdout and stderr separately.
- Every state has a word or a mark as well as a colour. `NO_COLOR` keeps the marks, bars and redraw.

Without UTF-8: `✓` is `+`, `✕` is `x`, `●` is `*`, `›` is `>`, `…` is `...`, and the bar is `#` on `.`.

**One download.**
```text
  Never Gonna Give You Up
  youtube.com, 1080p, to ~/Videos

  ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣶⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂  37%
  picture   78 MB of 212 MB   4.2 MB/s   0:32 left
```
The stage word is `details`, `picture`, `sound`, `joining` or `saving`, from `stage`. No total yet: the drifting cluster, and
"78 MB so far". It then becomes, with only the path on stdout:
```text
  ✓ Never Gonna Give You Up   212 MB in 0:51
/home/you/Videos/Never Gonna Give You Up.mp4
```
A GIF says which it is: `✓ Cat, falling   saved as GIF` or `✓ Cat, falling   saved as MP4 without sound, GIF needs ffmpeg`.

**Several downloads.**
```text
  ⣿⣿⣿⣿⣿⣷⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂  37%   Never Gonna Give You Up              78 MB   4.2 MB/s
  ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣀⠂⠂⠂⠂  70%   Coastline at 6 am, no edit           27 MB   2.9 MB/s
  ● live  03:12           Night drive, live from the st…       41 MB   0.2 MB/s
  3 running, 2 waiting, 1 saved, 1 failed
```
Running rows only, at most 8, then "and 4 more". Finished and failed ones print once above the block and scroll away. Redraw 5
times a second, and only if a line changed. Skipped links print first: `✕ skipped example.com/page, not supported`.

**Playlist.**
```text
  Road trip
  youtube.com, playlist, to ~/Videos/Road trip

  ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂  12 of 40
  ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⠂⠂⠂⠂⠂⠂  62%   13 Harbour at low tide               19 MB   3.1 MB/s
  ⣿⣿⣷⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂  18%   14 Side A, the first take             4 MB   2.2 MB/s
  ⣦⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂   4%   15 Studio reel, part two              1 MB   1.8 MB/s
  3 running, 24 waiting, 1 failed
```
It ends with `✓ Road trip   40 saved`, or `✕ Road trip   38 of 40 saved, 2 failed` with `stash retry 7` under it and exit code
1. An empty one is `✕ Nothing to save in this playlist`, also 1, because the contract sets `empty` together with `error`.

**Queue.**
```text
  #12  ⣿⣿⣿⣿⣿⣷⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂  37%   Never Gonna Give You Up         78 MB   4.2 MB/s
  #13  ⣿⣿⣿⣿⣶⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂ 12/40  Road trip                     playlist, 1 failed
  #14  waiting                 Together Forever                     youtube.com
  #15  paused 42%              Studio reel                 instagram.com, 10 MB
  #9   ✕ failed                Keep Singing                    stash retry 9
```
Empty: `Nothing in the queue.` The number comes first because every control takes it.

**History.**
```text
  ✓ Whenever You Need Somebody.mp4                          #8, 9 MB, 12 min ago
    ~/Videos/Music
  ✓ Road trip, 38 of 40 saved, 2 failed                      #7, 1.4 GB, 2 h ago
    ~/Videos/Road trip    stash retry 7
  ✕ youtube.com/watch?v=9bZkp7q19f0                                #6, yesterday
    This was removed from the site, or the link is wrong.
```

**Errors.**
```text
  ✕ #3 Keep Singing
    The site refused the download.
    stash retry 3
```
What happened, then the one thing to do. The line comes from [section 7](#7-errors-and-empty-states). The engine's own text shows
only with `--json`, in `stash history --json`, or when the code is `internal`. Bad input keeps its plain `error: ` line and exit code 2.

**Help.** Large logo, then today's overview with its headings in bold and its right column dim. Nothing else changes. Topic pages have no logo.
```text
  stash <link>          save it here, best quality
  download                 paste links one after the other
  stash queue           what is waiting and running
  stash help <command>  one command in full
```
These four lines come first, before "Usage".

**Serve and pair.**
```text
  (small logo)

  Token, shown once. Paste it in the phone, the browser or the extension:

3f9c0b7e52d1486fa9130c6be8d47f25a1b36e9047cc58d20f7be4913ad862a1

  listening   http://100.101.102.103:8765
  saving to   ~/Videos
  Ctrl-C stops it

  09:14  phone     stashed 1   youtube.com/watch?v=dQw4w9WgXcQ
  09:15  phone     refused     wrong token
  09:21  saved     Never Gonna Give You Up.mp4
```
Without `--pair` the token part is left out. When stdout is not a terminal, the `token` and `listening` lines stay exactly as today.
**No QR.** It is not cheap: it needs a QR encoder, and the pairing page would have to read the token from the address.

**Sites.**
```text
  YouTube / YouTube Music
      Videos, Shorts, playlists, audio only, captions and live streams.
      No sign-in.
  X / Twitter
      Public posts with video, GIF or photos. No sign-in.
```
Name in the text colour, notes dim and wrapped to at most 76. Piped: today's one line per site.

**With no words.** Worth having, because it is one prompt and no full-screen mode. Only when stdin and stderr are both terminals. Otherwise print the help.
```text
  (small logo)

  2 downloading, 1 needs you.

  Paste a link. Enter on its own leaves.
  › https://youtu.be/dQw4w9WgXcQ 720p
```
It reads whole lines, with no raw mode. After Enter, also take any lines that arrive within 50 ms, so several pasted links count as
one paste. Then it shows the downloads as above and asks again when they are finished. `?` prints the help. Ctrl-C and Ctrl-D leave.
The queue line is left out when there is nothing to say.

**Narrow.** Under 64 wide, sizes and speeds go. Under 48, the bar is 8 cells. Under 30, only the percentage and the title. Always cut, never wrap:
```text
  ⣿⣿⣿⣿⣿⣷⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂  37%  Never Gonna …
  ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣀⠂⠂⠂⠂  70%  Coastline at…
  2 running, 1 failed
```

**Piped.** No logo, colour, marks, bars or redraw. stdout holds paths only. stderr stays as it is today:
```text
queued #1 https://youtu.be/dQw4w9WgXcQ · video · up to 720p
#1 failed: The site refused the download.
```

**Check:** run every screen at 30, 47, 63, 80 and 120 wide: no line wraps. `stash <link> 2>/dev/null` prints paths only. `stash <link> 2>&1 | cat -v`
shows no `^[`. `NO_COLOR=1` shows no `38;` and no `[2m`. `LC_ALL=C` shows no byte over 127 except inside titles and paths.

## 5. Browser extension (N8)

Same colours and type as the web app. Flat: remove the folder-tab card, the blurred picture, the glass and the ball's shadow from today's
popup. The toolbar badge and menu text say "stash", lowercase.

**Popup.** 360 wide, padding 16, background `#0e0e0e`. From the top: item, format, where it goes, button.

| Part | Values |
| --- | --- |
| Item | Row on `#191919`, corners 21, padding 10: marble 46 round, title 15 / 600 on two lines at most, site 13 `#b4b4b0` |
| Format | Today's Default, Best, Smallest, Audio. 40 high, corners 20, on `#232323`, chosen `#343434`, no lines |
| Where | "Goes to **YouTube**" 13, and an "Options" text button on the right |
| Button | `#F2F2F0`, text `#0e0e0e` 15.5 / 600, 48 high, corners 24, full width |

| State | Item | Button | Notes |
| --- | --- | --- | --- |
| Checking | gray blocks, no pulse when Still | `stash`, 35% | Only if it takes over 150 ms |
| Ready | page title, site | `stash` | Enter presses it |
| Links selected on the page | "4 links", then up to 4 addresses, then "and 3 more" | `stash 4 links` | A "This page instead" text button |
| Video in a playlist | plus **Just this video** and **Whole playlist** | `stash` | As section 2 |
| Sending | same | `stash`, 50% | No spinner |
| Sent | same | `Stashed`, `#232323` with a gray tick | Closes after 1.1 s |
| Sent, some skipped | "3 stashed" and the skipped addresses | `Close` | Does not close by itself |
| Not a web page | "stash can't use this page." | `Close` | "Open a page with a video, then try again." |
| Refused | "stash can't use this link." and the row line from section 7 | `Close` | |
| Never paired | "Connect stash first." | `Connect` | Opens the options page |
| Not answering | "stash is not running." and "Start `stash serve` on this computer." | `Try again` | Link and format stay |
| Token refused | "stash needs a new token." | `Connect` | Opens the options page |

**Right-click menu.** One entry for each place, so the menu holds one or two at a time:

| Clicked on | Entry | Sends |
| --- | --- | --- |
| A link | `stash link` | the link |
| Selected text | `stash selected links` | every link in the selection, once each |
| The page | `stash page` | the page's address |

- To get the links behind selected words, read the selection with `scripting.executeScript`. A menu click or opening the popup already allows this in Chromium through [`activeTab`](https://developer.chrome.com/docs/extensions/develop/concepts/activeTab). It needs the `scripting` permission and no access to other sites. Test the same in Firefox. If the page does not allow it, send `selectionText` as `text`.
- No links in the selection: badge `!`, and the popup says "There is no link in what you selected."
- A link in a playlist gets just the video. The whole playlist is chosen in the popup.

**Badge, 4 seconds.** Sent: the number stashed, `#F2F2F0` on `#2b2b2b`. Failed: `!` in `#0e0e0e` on `#FF8A80`. After a failure the next
popup shows what went wrong first, once, with `Try again`. The button's tooltip says it too: "stash: not running". No notifications.

**Options.** One column, 380 wide: the arrow at 56, "stash", then Address, Token and one button, `Connect`. Labels are 13 sentence case,
not small capitals. Fields 52 high, corners 26, on `#191919`. Under the button, one line that screen readers announce:
"Connected. Saves to Downloads/Stash." · "Use an address on this computer, like http://127.0.0.1:8765." · "That token is not right. Run
`stash serve --pair` for a new one." · "Nothing answered. Is `stash serve` running?"

**Check:** in Chromium and Firefox: select a paragraph with 3 links, one twice: menu sends 2. Stop the host: menu shows `!`, popup then shows
"stash is not running." once. The popup never scrolls sideways and stays under 600 high.

## 6. Sound (N5)

Six sounds. One voice: a soft, damped, low tap. No bells, no melody, no rising run.

| File | Plays when | Is |
| --- | --- | --- |
| `stash.wav` | The host took at least one link, and the person pressed stash in the app | one tap that sinks |
| `done.wav` | A download finished | two taps, the second higher |
| `all-done.wav` | The last of two or more finished, and nothing is running or waiting | three taps, ending where it began |
| `fail.wav` | A download stopped for good and now needs the person | two low taps, falling |
| `tap.wav` | Any button, switch, tab or link is pressed, in the app and in the share popup | one short, quiet tap |
| `tick.wav` | The finger passes a tab while sliding along the nav bar | shorter and quieter still |

`tap` and `tick` play at once, beside the others, and the rules below do not apply to them.

**Silent, always:** scrolling, typing, progress, stages, the splash, automatic retries, things that finished while the app was closed, the CLI (no terminal bell)
and the extension.

**When several finish together**

1. Wait 300 ms after the first event and gather the rest. Play one sound: `fail`, else `all-done`, else `done`.
2. Then nothing for 4 s. What happens in those 4 s is dropped, never saved up. The exception is `all-done`, which plays when the 4 s are over.
3. Never two sounds at once. `stash` plays at once unless another sound is playing, then it is dropped.
4. A playlist is one download. Its items make no sound. Ending with some failed is `fail`.

**Volume.** The files peak at -9 dBFS, `tap` at -13 and `tick` at -17. Play them at 1.0 of the system's own level and never above. No volume setting. Never lower or pause
other audio.

| Platform | Rules |
| --- | --- |
| Android, stash on screen | Play natively with `SoundPool`, usage `MEDIA`, [the media stream](https://source.android.com/docs/core/audio/attributes), so the media volume sets it and a silent ringer does not mute it. Do not ask for audio focus. Do not play from the page: the host already owns sound. The host already sees every event above, and the page only reports presses, with `click(name)` |
| Android, stash not on screen | The notification makes the sound, through its channel, so silent mode, Do not disturb and the person's own channel settings hold. Two new channels, "Finished" (`done.wav`) and "Needs you" (`fail.wav`), normal importance. A channel's sound [cannot be changed after it is made](https://developer.android.com/develop/ui/views/notifications/channels), so use new ids and delete `download_alerts`. Progress stays on its silent channel. Group them so only the summary alerts |
| Android, both | If stash is on screen, post the notification silently. One event never makes two sounds. With the Sounds switch off, post on silent notifications too |
| Web app | One `AudioContext`, made or resumed on the first click or key, as [browsers require](https://developer.chrome.com/blog/autoplay). If it is not `running` when an event comes, drop the sound. Silent while the tab is hidden. Set `navigator.audioSession.type = 'ambient'` where it exists |
| Desktop | Play only while the window has focus. Otherwise the system notification follows the system's own rules, and stash adds nothing |

**Setting.** One switch in Settings, under Look & feel: "Sounds", "Soft clicks, and a sound when something is stashed, saved or stuck". On at first. It replaces
the Sound row under Notifications.

**The files** come from [`design/sound/make.mjs`](../design/sound/make.mjs) and are in `web/app/assets/sounds/`. Mono, 44.1 kHz, 16-bit.
Run `node design/sound/make.mjs` to make and check them, or add `--check` to only check. **Nobody has listened to them yet.** They were only measured:
they start and end on a zero sample. Length, spectral centroid and size: `stash` 140 ms, 543 Hz, 12 kB. `done` 260 ms,
536 Hz, 23 kB. `all-done` 360 ms, 511 Hz, 32 kB. `fail` 280 ms, 334 Hz, 25 kB.

**Check:** finish 5 downloads within a second: one sound. Phone on silent with the media volume up: sounds on screen, none from notifications. Play music: it does not dip.
Load the web app and let something finish without touching the page: no sound and no console error. Someone listens on a phone speaker.

## 7. Errors and empty states

The client picks the words from `error_code`. A code it does not know counts as `internal`. The row line fits one line at 378 wide.

| `error_code` | Row | Full page | Action |
| --- | --- | --- | --- |
| `refused` | "The site refused it" | "The site refused the download. This often passes. Try again in a few minutes." | Retry |
| `bot_check` | "YouTube wants a sign-in check" | "YouTube asked for a sign-in check. This often passes. Try again in a few minutes." While it waits to try again by itself: "YouTube wants a sign-in check. Trying again soon" | Retry |
| `removed` | "No longer on the site" | "This was removed from the site, or the link is wrong." | Remove |
| `sign_in` | "Needs an account" | "The site only shows this to people who are signed in. stash cannot sign in." | Open link |
| `region` | "Not available in your country" | "The site does not show this in your country." | Remove |
| `network` | "No connection" | "The connection dropped. What was downloaded is kept." | Retry |
| `disk_full` | "Not enough space" | "There is not enough space left. Free some up, then try again. What was downloaded is kept." | Retry |
| `folder_lost` | "Can't open the folder" | "stash can no longer open the folder it saves to. Choose it again to carry on." | Choose folder |
| `unsupported` | "Not supported" | "stash does not support this link." | Remove |
| `empty` | "Nothing to save in this playlist" | "Nothing to save in this playlist" | Remove |
| `internal` | "Something went wrong" | "Something went wrong in stash." and the engine's own `error` text under it, dim | Retry |

- The row's action is its icon, or a 34 high pill for "Open link" and "Choose folder". On the page it is the main button, white. Every failed row also has the small Remove the Queue already needs. When the action is Remove, that is the only one.
- After three failed tries (`attempts >= 3`) the action becomes "Send a report", beside Remove. Until reports have a destination, keep Retry.
- `folder_lost` stops the whole Queue. Ask once, in one sheet or dialog. In the web app the folder is on the computer, so the action is Retry.
- Text is `#FF8A80`. Nothing shakes in the list and no failed row is filled red.
- `missing_subtitles` is not an error: "Saved without English captions", in `#b4b4b0`. Three or more languages: "Saved without 3 captions".
- In the CLI the full page line shows, then `stash retry 3`, `stash remove 3`, or for `folder_lost` `Use --out to pick another folder.`

| Empty place | Words | Action |
| --- | --- | --- |
| Queue, Vault | As in BUILD-REQUIREMENTS, with their glyphs | none |
| A folder in the Vault | "Nothing in this folder" and "What you stash into it shows up here.", with the Vault's glyph | none |
| Vault filter | "No audio here." (video, photos, GIFs, playlists) | none |
| Search | "Nothing called “coast”." | none |
| Rules | "Everything lands in Downloads/stash. Rules sort it into folders for you." and the starter folders | "Add these folders", "Make my own" |
| A tried link with no match | "Goes to Downloads/stash. No rule fits." | none |
| Right side, nothing chosen | "Pick a download to see it here." or "Pick a folder to see it here." | none |
| Web app cannot reach the host | "stash is not answering. Check that it is running on your computer." | Try again |

Only the Queue and the Vault have a drawing. The rest is one line, 14, `#8c8c89`, in the middle of its space.

**Check:** give a job each code in turn: right row, right page, one action. At 378 wide and normal text size no row line is cut.

## 8. Accessibility floor

**Focus order.** Header left to right, then content top to bottom, then the nav last. On the desktop and wide tablets: rail, list, page.

- Home: copied link chip, field, stash, then the preview. A sheet or dialog takes focus, keeps it, closes on Escape or Back, and gives it back to what opened it.
- The Queue is a list. Arrow keys move between rows, Enter opens, Tab goes to the row's buttons. A finishing or arriving row never moves focus. If the focused row goes, focus the next one, then the one before, then the header.
- Focus shows as a 2 px `#f2f2f0` outline, 2 px away, for keyboard use only.

**Names.** A name says what will happen, and the thing it happens to:

| Control | Name | Control | Name |
| --- | --- | --- | --- |
| Back | "Back" | Pause, Resume, Retry on a row | "Pause Coastline at 6 am" |
| Pause all | "Pause all" / "Resume all" | Remove on a row | "Remove Coastline at 6 am" |
| Queue tab with 3 running | "Queue, 3 downloading" | Bolt | "Do Coastline at 6 am now" |
| New folder, Rules, Sort, Search | "New folder", "Rules", "Sort", "Search" | Clear in the bar | "Clear" |
| stash with several links | "stash 4 links" | Copy link line | "Copy link" |
| Spotlight | title, "37 percent, 2 more downloading" | Playlist row | title, "12 of 40 saved" |

- Tabs are four plain tabs, with the open one marked as current. The name chip, big icon, dots, glyphs, grain and halftone are hidden from screen readers.
- Announce politely: "Stashed 4 links", "3 links skipped", finished and failed. Never announce percentages or stages.
- A sentence rule is read as its whole sentence. Each blank is a button: "Type, video", "Site, youtube.com", "Folder, YouTube".

**Contrast**, worked out from the colours. Text needs 4.5:

- **Text:** `#F2F2F0` on `#0e0e0e` 17.2. `#b4b4b0` on `#191919` 8.5. `#FF8A80` (failures) on `#191919` 7.7. `#0e0e0e` on `#F2F2F0` 17.2.
- **Dimmest text allowed:** `#8c8c89`, 5.2 on `#191919`, 4.9 on `#1f1f1f`, 4.7 on `#232323`.
- **Too dim:** `#7f7f7f` on `#191919` is 4.4. Use `#8c8c89`. `#E5484D` on `#191919` is just under 4.5, so only for marks and dots, not text.

Text on a picture: `#d2d2d0` or lighter, and at least 4.5 against a white picture under its veil. Inactive icons need 3.

**Text size.** At 200% (the largest Android font size): titles wrap to 2 lines, rows grow, nothing overlaps. The Queue's side by side medium layout becomes
one column above 130%. Strip values wrap under their labels. Nav, rail and marbles do not grow. The bar's button keeps its words and the field shrinks.

**Targets.** 48 by 48 on touch, 32 by 32 with a mouse, 8 apart or with a bigger invisible area. Everything held or dragged has another way: hold and
right click also open from the keyboard's menu key, and the rail works by click and by Tab.

**Reduced motion.** Fades of 200 ms or less may stay on phones. Nothing slides, grows, turns, ripples or loops. The ripple, glyphs, wall of links, folder
colours and running light stand still. Progress still fills, in steps. Sounds are a separate switch.

**Check:** do a whole stash, pause, resume and open with only a keyboard, then with only TalkBack. Repeat at 200% text and with reduced motion.
Turn the page gray: every state can still be told apart.

## Choices the owner can overrule

1. Several links show as a plain list in the preview, with nothing to tick.
2. A video inside a playlist stashes just the video unless "Whole playlist" is chosen.
3. Skipped links stay as a note on top of the Queue until closed, instead of a passing message.
4. A playlist with even one failed item goes to Needs you.
5. A tablet held upright shows the Spotlight beside the list from 680 of content width. Below that, one centred column.
6. Between 840 and 979 wide, the list is 340 so its page still fits beside it.
7. In the CLI the logo shows only on help, serve and the empty prompt. Teal is only for the arrow and the prompt.
8. `stash` with no words asks for a link instead of printing the help.
9. No QR code when pairing.
10. The extension's popup loses its folder-tab card and blurred picture to match the flat look.
11. Six sounds, on at first, one switch, no volume.
12. On the desktop, sounds play only while the window has focus.
13. "Finished" and "Needs you" stop popping up over other apps on Android and only appear in the shade.

## Not settled

1. **`skipped[].reason`** has no fixed values in the contract. This guide assumes the same words as `error_code`. The engine tries unknown sites as plain files, so many bad links will fail later as a row and not be skipped.
2. **Title and picture before stashing.** No host method reads them, so on Android and the web the preview can only show the address, the site and the folder. The desktop can ask the engine.
3. **A partly failed playlist's `state`** is not in the contract. Clients should look at `items.failed`.
4. **Which sites get "Just this video / Whole playlist".** Without a network call only YouTube's `v=` with `list=` can be recognised.
5. **The extension only reaches `stash serve`.** With only the desktop app running it will say "stash is not running."
6. **Reports** still need a destination (BUILD-REQUIREMENTS, Decisions 1), so "Send a report" cannot ship yet.
7. **The sounds need a listener**, on a phone speaker first.
