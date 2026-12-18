# `download` command line: screens and output

The command-line front end uses the same look as the Android app: dark terminal, monochrome text,
braille "halftone" progress, and red kept for two things only, a live recording and a failure.
Everything a script reads goes to **stdout**; everything a person reads goes to **stderr**.

Transcripts below were captured on Linux from this branch, at 80 and 40 columns, with a local test
server standing in for websites.

## Commands

```
download <link or text>          save the links; words like 720p, "as music", "no subtitles" set options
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

`download help`, `download --help` and a bare `download` in a terminal print the overview; `download
help <topic>` and `download <command> --help` print one page (topics: get, paste, run, queue, history,
pause, resume, retry, cancel, remove, prefs, serve, sites, probe, words, json, exit). The pages live in
`rust/cli/src/help.rs`: headings bold, the right column dim and wrapped to the terminal (under the
command when the terminal is narrow), plain text when piped or with `NO_COLOR`.

Flags anywhere: `--out DIR`, `--data DIR`, `--jobs N` (default 3), `--batch-file FILE` / `-a FILE`
(`-` is stdin), `--no-ffmpeg`, `--json`. The old flag forms (`--probe`, `--sites`, `-a`) and the bench
harness's `download --data D --out O "<url> words"` still work unchanged.

## Design rules

- **Monochrome.** Normal text, dim for secondary detail (queued, sizes, speeds, hints).
- **Halftone progress.** 16 braille cells: full cells `⣿`, the edge cell part-filled
  (`⡀ ⣀ ⣄ ⣤ ⣦ ⣶ ⣷`), the rest a dim dotted track `⠂`. With no total yet, a small `⣀⣤⣀`
  cluster drifts along the track.
- **Red only for live and failed.** `● live 03:12` for a live recording; `✕ … failed` lines and the
  "N failed" count.
- **Fits the terminal.** Rows and the summary line are cut, never wrapped, so the live block redraws
  in place on a narrow window.
- **Plain when not a terminal.** When stderr is not a terminal (a pipe, a log, `TERM=dumb`) nothing
  is redrawn and no colour is used; `NO_COLOR` turns colour off in a terminal. Without a UTF-8 locale
  the glyphs fall back to ASCII (`#`, `.`, `x`, `*`).

## Screens

### Saving links (terminal)

The live block, redrawn in place while jobs run (80 columns):

```
  + #1  http://127.0.0.1:8799/slow.bin  · video · best
  + #2  http://127.0.0.1:8799/two.bin  · video · best
  + #3  http://127.0.0.1:8799/missing  · video · best
  ✕ #3 failed: The server answered HTTP 404 for this link
  ⣶⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂   5%   slow.bin                   generic · 206 KB · 68 KB/s
  ⣶⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂   5%   two.bin                    generic · 206 KB · 68 KB/s
  2 running · 1 failed
```

At 40 columns the site, size and speed drop off and the row still fits:

```
  ⣶⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂   5%   slow.bin
  ⣶⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂   5%   two.bin
  2 running · 1 failed
```

Other row states: `● live  03:12` (red), `merging`, `queued`, `paused 42%`, `failed` (red),
`canceled`, `saved`.

Ctrl-C once stops: live recordings are finalised and kept, other downloads continue next time.
Ctrl-C twice quits at once.

### Saving links (piped or logged)

```
$ download "http://127.0.0.1:8798/clip.mp4 720p"
queued #1 http://127.0.0.1:8798/clip.mp4 · video · up to 720p
o/clip.mp4
$ echo $?
0

$ download http://127.0.0.1:8798/missing.mp4
queued #2 http://127.0.0.1:8798/missing.mp4 · video · best
#2 failed: The server answered HTTP 404 for this link
$ echo $?
1
```

The `queued …` and `#2 failed …` lines are on stderr; stdout carries only the saved path.

### Queue

```
$ download queue
  #2    failed                  http://127.0.0.1:8798/missing.mp4
```

While something is running, each row is the same halftone row as the live block, with its job
number. `download queue --watch` redraws it until Ctrl-C. Read-only views like this one work while
another process owns the data folder; they never change the stored state.

### History

```
$ download history
  ✕  http://127.0.0.1:8798/missing.mp4                         #2 · generic · 0s
     The server answered HTTP 404 for this link
  ✓  clip.mp4                                                  #1 · generic · 0s
     o/clip.mp4
```

### Preferences

```
$ download prefs
  mode       video
  height     best
  format     original
  subtitles  saved when the site has them
  playlists  follow the link

$ download prefs "as music 1080p"
  understood: audio only, up to 1080p
  mode       audio only
  height     up to 1080p
  …
```

### Queue controls from another terminal

`pause`, `resume`, `retry`, `cancel` and `remove` work whether or not another process owns the data
folder. If nothing else is running they act directly. If `download serve` or a running
`download <link>` owns the folder, the request is handed to it and it answers:

```
$ download pause 1
pause #1
  done by `download serve`

$ download resume 1
resume #1
  done by `download serve` and runs it there
```

The owning process notes it in its own log:

```
pause #1 (asked by another process)
#1 paused: slow.bin
```

Bad input is refused before anything is sent:

```
$ download pause 0
error: not a job number: 0          (exit 2)
$ download pause 99
#99: No such job                    (exit 1)
$ download pause 3                  (a finished job)
#3: cannot pause a job that is done (exit 1)
```

### `download serve`

```
$ download serve --pair --out ~/Videos/Download
token 3f9c…a1                                   (stdout, shown once)
listening http://127.0.0.1:8765                 (stdout)
  shown once: put it in the Shortcut as the header  Authorization: Bearer <token>
  `download serve --pair` makes a new one and the old one stops working
  saving to /home/you/Videos/Download · Ctrl-C stops
127.0.0.1  201  POST /v1/downloads  queued #1 https://…
127.0.0.1  401  GET /v1/downloads  missing or wrong token (Authorization: Bearer <token>)
127.0.0.1  403  GET /v1/downloads  requests from web pages are not accepted
127.0.0.1  413  POST /v1/downloads  the body is larger than 4096 bytes
pause #1 (asked by another process)
#1 paused: slow.bin
/home/you/Videos/Download/clip.mp4              (stdout, when a job is saved)
```

4xx lines are red in a terminal. Setup, API and security are in [IOS-SHORTCUT.md](IOS-SHORTCUT.md).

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
| 1 | a job failed, or a control was refused (no such job, wrong state) |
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
