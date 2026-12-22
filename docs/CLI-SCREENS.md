# `download` command line: screens and output

The design is [UX-GUIDE.md](UX-GUIDE.md) section 4: the app's name and arrow are **stash**, the command
stays `download`. This page holds what a script can rely on (stdout, `--json`, exit codes) and what a
terminal shows. Everything a script reads goes to **stdout**; everything a person reads goes to
**stderr**.

Transcripts below were captured on Linux from this branch, with a local test server standing in for
websites and long temporary folders shortened to `~/Videos`.

## Commands

```
download <link or text>          save the links; words like 720p, "as music", "no subtitles" set options
download - [words]               the same, links from standard input, one per line
download                         in a terminal: paste links one after the other
download paste [words]           the links on the clipboard (or piped in)
download run                     run what is queued
download queue [--watch]         what is waiting and running
download history [--limit N]     saved, failed and canceled (history clear: forget them)
download pause|resume|retry|cancel|remove <id…|all>   also while serve or a download runs
download prefs [words|reset]     remembered options
download serve [--listen IP[:PORT]] [--pair] [--plain-http]   accept links from a phone (IOS-SHORTCUT.md)
download sites | --sites         what each site supports
download probe <url> | --probe <url>   extractor output as JSON
download help [topic]            the overview, or one page per command
```

`download help`, `download --help` print the overview; `download help <topic>` and
`download <command> --help` print one page (topics: get, paste, run, queue, history, pause, resume,
retry, cancel, remove, now, prefs, serve, sites, probe, words, json, exit).

A bare `download` asks for links when stdin and stderr are both terminals (and `--json` is not
given). Otherwise it runs what is queued, and with nothing queued prints the overview.

Flags anywhere: `--out DIR`, `--data DIR`, `--jobs N` (default 3), `--batch-file FILE` / `-a FILE`
(`-` is stdin), `--no-ffmpeg`, `--json`. In a batch file or standard input, a line starting with `#`
is a comment.

## Several links

Links can be arguments, lines of `--batch-file FILE`, or lines of standard input (`download -`). A
link given twice is taken once. Something written as a link that cannot be taken (`ftp://…`,
`example.com/page`) is named on stderr as `skipped …, not supported`, the rest are saved, and the
exit code is 1.

## Look

- **Colour.** Text in the terminal's own colour; bold for headings; dim for sizes, speeds, sites and
  hints; teal only for the arrow and the `›` prompt; red only for `✕`, "failed" and `● live`.
  Truecolor when `COLORTERM` is `truecolor` or `24bit`, 256 colours when `TERM` has `256color`, else
  16. stdout and stderr are decided separately. No colour when `NO_COLOR` is set, `TERM=dumb`, or the
  stream is not a terminal.
- **Without UTF-8** (`LC_ALL`, `LC_CTYPE`, `LANG`): `✓ ✕ ● › …` become `+ x * > ...`, bars are `#` on
  `.`, and the logo is the word `stash`. Only titles and paths keep other characters.
- **Logo** on `download help` (large from 64 columns, small from 36), the prompt and `download serve`
  (small, from 36). Never piped.
- **Narrow.** Lines are cut, never wrapped. Under 64 columns sizes and speeds go; under 48 the bar is
  8 cells; under 30 only the percentage and title. Printed paths, a serve token and prose such as
  help and error messages are not cut: paths stay whole, prose is wrapped between words.
- **Redraw** five times a second, only when a line changed, and again after a resize. The cursor is
  hidden only while a frame is written, so Ctrl-C, a signal or a crash cannot leave it hidden.

## Screens (80 columns)

### One download

```
  Me at the zoo
  youtube.com, 1080p, to ~/Videos

  ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿ 100%
  joining
```

then, with only the path on stdout:

```
  ✓ Me at the zoo   522 KB in 0:02
~/Videos/Me at the zoo [jNQXAC9IVRw].mp4
```

While downloading, the line under the bar reads `3.2 MB of 40 MB   1.1 MB/s   0:34 left`. The total is
worked out from the share done, so for segmented streams it is an estimate. With no total, a `⣀⣤⣀`
cluster drifts along the track.

### Several

```
  ✕ skipped example.com/page, not supported
  ✓ quick.bin   1 MB in 0:00
~/Videos/quick.bin
  ✕ #4 127.0.0.1:8798/missing
    The server answered HTTP 404 for this link
    download retry 4
  ⣿⣀⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂   7%   slow.bin                           3.2 MB    1.1 MB/s
  ⣿⣀⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂   7%   two.bin                            3.2 MB    1.1 MB/s
  2 running, 1 saved, 1 failed
```

At most 8 running rows, then "and N more".

### Playlist

```
  Data Analysis with Dr Mike Pound
  youtube.com, playlist, to ~/Videos/Data Analysis with Dr Mike Pound

  ⣿⣿⣿⣦⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂  1 of 11
  ⣿⣿⣿⣿⣿⣀⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂  32%   02 Data Analysis 0: Introducti…    4.2 MB    2.3 MB/s
  ⣿⣿⣿⣿⣿⣿⣿⣿⣶⠂⠂⠂⠂⠂⠂⠂  55%   03 Data Analysis 1: What is Da…    6.2 MB    2.2 MB/s
  3 running, 7 waiting
```

It ends with `✓ Data Analysis with Dr Mike Pound   11 saved`, or `✕ … 38 of 40 saved, 2 failed` with
`download retry 7` under it.

### Piped or logged

```
$ download "http://127.0.0.1:8798/clip.mp4 720p"
queued #1 http://127.0.0.1:8798/clip.mp4 · video · up to 720p
o/clip.mp4

$ download http://127.0.0.1:8798/missing.mp4
queued #2 http://127.0.0.1:8798/missing.mp4 · video · best
#2 failed: The server answered HTTP 404 for this link
```

The `queued …`, `skipped …` and `#2 failed …` lines are on stderr; stdout carries only saved paths.

### Queue

```
  #3   paused 4%               slow.bin                  127.0.0.1:8798, 1.9 MB
  #5   ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⠂⠂⠂⠂⠂   1/3  Road trip                     playlist, 1 failed
  #2   ✕ failed                127.0.0.1:8798/missing          download retry 2
```

A playlist is one row. `--watch` redraws until Ctrl-C. Piped, the same without marks or bars:
`#2  failed  127.0.0.1:8798/missing  download retry 2`. Empty: `Nothing in the queue.`

### History

```
  ✓ Coast, 1 of 2 saved, 1 failed                                   #9, 1 h ago
    ~/Videos/Coast    download retry 9
  ✕ 127.0.0.1:8798/missing                                         #2, just now
    The server answered HTTP 404 for this link
```

Piped, each entry starts with the word `saved`, `failed` or `canceled` and paths are whole.

### Errors

A failed download says what happened and what to type. Until the engine reports `error_code`, the
middle line is the engine's own message and the action is always `download retry N`.

### Preferences and controls

```
$ download prefs "as music 1080p"
  understood: audio only, up to 1080p
  mode       audio only
  height     up to 1080p
  …

$ download pause 1
  pause #1
  done by `download serve`
```

`pause`, `resume`, `retry`, `cancel` and `remove` work whether or not another process owns the data
folder; if one does, the request is handed to it. Bad input is refused before anything is sent:
`error: not a job number: 0` (exit 2), `#99: No such job` (exit 1).

### `download serve`

In a terminal:

```
    █           █            █
  ▄ █ ▄   ▄█▀▀ ▀█▀ ▄▀▀█ ▄█▀▀ █▀▀▄
   ▀█▀    ▄▄█▀  █▄ ▀▄▄█ ▄▄█▀ █  █

  Token, shown once. Paste it in the phone, the browser or the extension:

<token>

  listening   http://127.0.0.1:8765
  saving to   ~/Videos
  Ctrl-C stops it

  07:18  phone     stashed 1   127.0.0.1:8798/quick.bin
  07:18  phone     refused     wrong token
  07:18  saved     quick.bin
```

`phone` is a request without browser headers, `browser` one from the web app or an extension. With
stdout piped, nothing changes from before: `token <token>` and `listening http://…` on stdout, one
`peer  code  request` line per request on stderr, and saved paths on stdout. Setup, API and security
are in [IOS-SHORTCUT.md](IOS-SHORTCUT.md).

### `download sites`

In a terminal each site's name, with its notes dim and wrapped to 76 columns. Piped, one
`name: notes` line per site.

## `--json`

stdout becomes JSON lines (one event per line) for running commands, or one JSON document for
listings. stderr is unchanged.

| Command | stdout |
|---|---|
| `download <link> --json` | `{"event":"queued","job":{…}}`, then `done`, `failed`, `retry` or `state` events with the job |
| `pause/resume/retry/cancel/remove --json` | `{"event":"pause","id":1}` per job |
| `queue --json`, `history --json` | `{"jobs":[…]}` |
| `serve --json` | `{"event":"paired","token":…}`, `{"event":"listening","url":…,"out":…}`, then job events |
| `probe` | the extractor's JSON |

A job object: `id`, `kind`, `state`, `url`, `title`, `site`, `progress`, `bytes`, `live`, `error`,
`files` (full paths on the CLI, file names only from `serve`), `options`, `parent`, `index`,
`created`, `updated`, and `items` for playlists.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | done |
| 1 | a job failed, a link was skipped, or a control was refused (no such job, wrong state) |
| 2 | bad input (bad job number, bad flag value, bad `--listen`) |
| 75 | the data folder is owned by another process that did not answer (for example `download prefs …` while `serve` runs) |
| 130 | interrupted with Ctrl-C |
| 141 | stdout was closed early, as in `download history | head -1`; no panic, no error text |

## How cross-process controls work

One process owns a data folder at a time (`<data>/lock`). Controls from another process go through
`<data>/control/`:

1. The client writes `<stamp>-<pid>-<random>.req` atomically (temp file, then rename), mode 0600 in a
   0700 folder. The request is JSON: `{"v":1,"action":"pause","ids":[1,2],"all":false}`. Unknown
   fields, unknown actions, job number 0, both ids and `all`, or more than 1000 ids are refused.
2. The owner checks the folder every 200 ms (`serve`) or every other progress tick (a running
   download), claims a request by renaming it, applies it to its own engine, and writes a `.reply`.
   It reads at most 16 requests per check, skips files over 64 KiB and anything that is not a plain
   file.
3. The client waits up to 5 seconds. If no answer comes, it takes its request back and exits 75, so a
   late owner never acts on a request the user already saw fail.
4. Leftover files from crashed processes are cleaned up after 60 seconds.

Tested with two real processes in `rust/cli/tests/control.rs`: controls reach `download serve` and a
running `download <link>`, wrong input gets exit 1 or 2, `cancel all --json` reports each job, a junk
request file gets an "unknown action" reply, and the folder is empty afterwards.
