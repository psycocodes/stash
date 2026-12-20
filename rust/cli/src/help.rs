//! `download help [topic]`: the overview and one page per command, in the CLI's quiet monochrome look.
//!
//! Pages are written in a tiny markup so they stay readable here and render the same everywhere:
//!   `# Title`          a heading (bold in a terminal)
//!   `left | right`     a two-column row: `left` as typed, `right` dim; rows next to each other line up
//!   `> text`           dim prose, wrapped to the terminal
//!   anything else      printed as is
//! Colour only when stdout is a terminal and NO_COLOR is unset; piped help is plain text.

use std::io::IsTerminal;

const OVERVIEW: &str = "\
download | save media from links, from the command line (Stash)

# Usage
  download <link…> [words] | save the links into this folder, best quality
  download <command> [args] | one of the commands below

# Quick start
  download https://youtu.be/dQw4w9WgXcQ | one video, best quality
  download https://youtu.be/dQw4w9WgXcQ 720p | at most 720p
  download <playlist link> as music | every item, audio only
  download paste | the link you just copied
  download queue | what is downloading right now

# Save
  download <link…> [words] | queue the links and download them (also: download get …)
  download paste [words] | links from the clipboard, or from text piped in
  download -a FILE | links from a file, one per line (- reads stdin)
  download run | finish what is queued, after Ctrl-C or a crash

# Watch
  download queue [--watch] | waiting, running, paused and failed downloads
  download history [--limit N] | saved, failed and canceled, newest first
  download history clear | forget finished entries (files stay)

# Control  (works while another download or serve is running)
  download pause <#…|all> | stop for now, keep what is downloaded
  download resume <#…|all> | carry on from where it stopped
  download retry <#…|all> | try a failed download again
  download cancel <#…|all> | stop and drop the partial download
  download remove <#…|all> | take it off the list

# Settings
  download prefs | show the options every download starts from
  download prefs <words> | remember options, e.g. download prefs as music 1080p
  download prefs reset | back to video, best quality

# Phone
  download serve | take links from an iPhone Shortcut (download help serve)

# Info
  download sites | what each site supports
  download probe <link> | what the site offers for a link, as JSON

# Words  (anywhere after the link; download help words)
  as music, audio, mp3 | audio only
  720p, 1080p, 4k, hd, best | highest quality to fetch
  compatible | H.264 + AAC, plays everywhere (needs ffmpeg)
  no subtitles | skip captions (saved by default when the site has them)
  whole playlist, only this | a playlist link: every item, or just this one

# Flags  (anywhere on the line)
  --out DIR | where files are saved (default: this folder)
  --jobs N | downloads at once (default 3)
  --json | machine-readable output on stdout (download help json)
  --data DIR | queue and settings folder (default ~/.local/share/download)
  --no-ffmpeg | do not use ffmpeg; pick formats that come as one ready file
  -h, --help | this page; download <command> --help for one command

> More: download help <command>, for example download help serve. Topics: get, paste, run, queue, history, pause, resume, retry, cancel, remove, now, prefs, serve, sites, probe, words, json, exit.";

const GET: &str = "\
download <link…> [words] | save media from links (also: download get …)

# What it does
> Finds every link in what you type, queues one download per link, and runs the queue until it is done. Three run at once (--jobs N). Files are saved in the current folder unless you pass --out DIR, named after the title. The saved path of each file is printed on stdout, so scripts can use it.

# Examples
  download https://youtu.be/dQw4w9WgXcQ | best quality, video
  download https://youtu.be/dQw4w9WgXcQ 1080p no subtitles | at most 1080p, no captions
  download \"https://… https://… as music\" | two links, both audio only
  download --out ~/Music <playlist link> as music | the whole playlist into ~/Music
  download -a links.txt 720p | every link in a file
  cat links.txt | download -a - | the same, piped

# While it runs
> Each download gets a row: a halftone bar, the percentage, the name, the site, the size and the speed. A live stream shows a red dot and the time recorded. Failures are red, everything else stays quiet.
  Ctrl-C | stop: live recordings are finished and kept, the rest continue next time (download run)
  Ctrl-C twice | quit at once
  another terminal | download pause 2, download queue … still work

# Words
> Words like 720p, as music or no subtitles change the options for this command only, on top of your preferences (download prefs). See download help words.";

const PASTE: &str = "\
download paste [words] | save the links you copied

# What it does
> Reads the clipboard (wl-paste, xclip, xsel, pbpaste or PowerShell, whichever is installed) and saves every link in it. Only the links are taken from copied text: a caption that says \"music\" does not switch to audio. Words you type after paste still count.

# Examples
  download paste | the copied link, with your preferences
  download paste as music | the copied link, audio only
  echo \"https://…\" | download paste | text piped in instead of the clipboard

# If it says no clipboard tool
> Install wl-clipboard (Wayland) or xclip (X11), or pipe the text in.";

const RUN: &str = "\
download run | finish what is queued

# What it does
> Runs everything still waiting: downloads stopped with Ctrl-C, ones left by a crash, and ones resumed or retried. Partly downloaded files carry on from where they stopped. Downloads that finished but were not merged yet are merged first.

# Example
  download run --jobs 5 | five at once";

const QUEUE: &str = "\
download queue [--watch] | what is waiting and running

# What it shows
> One row per download that is not finished: its number, its state or progress bar, the name and the site. Saved and canceled ones are in download history. The number (#3) is what pause, resume, retry, cancel and remove take.

# Options
  --watch | keep redrawing until Ctrl-C
  --json | {\"jobs\":[…]} on stdout

# States
  queued | waiting for a free slot
  ⣿⣿⣶⠂⠂ 42% | downloading
  ● live 03:12 | recording a live stream (red)
  merging | joining video and audio with ffmpeg
  paused 42% | stopped by you, partial download kept
  failed | see the reason in download history; download retry <#>

> Safe to run while another download or download serve is running: it only reads.";

const HISTORY: &str = "\
download history [--limit N] | saved, failed and canceled downloads

# What it shows
> Newest first, 20 unless --limit says otherwise. Saved ones show ✓ and where the file is. Failed ones show ✕ and the reason, in red.

# Examples
  download history --limit 50 | more entries
  download history --json | {\"jobs\":[…]} for scripts
  download history clear | forget finished entries; saved files are not touched";

const CONTROL: &str = "\
download pause|resume|retry|cancel|remove|now <#…|all> | change downloads in the queue

# Actions
  pause | stop for now; what is downloaded so far is kept
  resume | carry on a paused download from where it stopped
  retry | try a failed or canceled download again
  cancel | stop and drop the partial download (saved files are not touched)
  remove | take it off the list; pause or cancel a running one first
  now | do it now: it starts first and other running downloads wait (a live recording keeps going)

# Examples
  download pause 3 | one download (#3 works too)
  download pause 3 4 7 | several
  download cancel all | every download it applies to
  download retry all --json | {\"event\":\"retry\",\"id\":…} per download

# While something else is running
> If download serve or another download is running, the request is handed to it and it answers: you see done by `download serve`, and that process shows pause #3 (asked by another process). resume and retry then run the download there; otherwise they run it here, like download run.

# Exit codes
  0 | done
  1 | no such download, or it cannot be changed now (for example pausing one that is saved)
  2 | not a download number
  75 | the running process did not answer within 5 seconds";

const PREFS: &str = "\
download prefs [words|reset] | the options every download starts from

# Examples
  download prefs | show them
  download prefs as music 1080p | audio only, at most 1080p, from now on
  download prefs compatible no subtitles | H.264 + AAC, no captions
  download prefs reset | back to video, best quality, original format

# How words combine
> Preferences are the starting point. Words on a single command (download <link> 720p) change only that command. download prefs shows what it understood before saving. The words are listed in download help words.";

const WORDS: &str = "\
words | options you can type in plain words, after a link or after prefs

# Mode
  as music, audio, mp3, m4a, song, podcast | audio only
  video, clip, movie | video (the default)

# Quality  (the highest it will fetch; lower when the site has nothing higher)
  144p … 720p, 1080p, 1440p, 2160p, 4320p | exactly that limit
  hd, full hd, 2k, 4k, 8k | 720p, 1080p, 1440p, 2160p, 4320p
  best, highest, original | no limit (the default)

# Format
  compatible, mp4, h264, aac | H.264 video and AAC audio, plays on anything; needs ffmpeg

# Subtitles
  subtitles, subs, captions | save captions when the site has them (the default)
  no subtitles, no subs, no captions | skip them

# Playlists
  whole playlist, album, everything | every item of a playlist link
  only this, just this, single | only the video the link points at
  (neither) | follow the link (the default)

> Words inside a link never count: https://site/music/video stays a video. Unknown words are ignored.";

const SERVE: &str = "\
download serve [--listen IP[:PORT]] [--pair] [--plain-http] | take links from an iPhone Shortcut

# What it does
> Runs a small private server. A Shortcut on the phone sends it a link; this computer downloads it into --out. Files stay on this computer. Setup, step by step: docs/IOS-SHORTCUT.md.

# First time
  download serve --pair --out ~/Videos | prints a token once; put it in the Shortcut
  tailscale serve --bg 127.0.0.1:8765 | reach it from the phone over HTTPS, on your tailnet only

# Options
  --pair | make a new token; the old one stops working at once
  --listen 100.x.y.z | listen on this computer's Tailscale address instead of 127.0.0.1
  --listen 192.168.x.y --plain-http | home Wi-Fi only, unencrypted; you accept that others on it can read the token
  --json | {\"event\":\"listening\",…} and job events on stdout

# What it accepts
> One link per request, with typed options (mode, max_height, subtitles, compat, playlist), and only with the token. It never listens on every network or on a public address, refuses requests from web pages, and never sends back where files are on disk. While it runs, download queue, history and pause … work from another terminal.

# Stop
  Ctrl-C | stop; unfinished downloads continue next time";

const SITES: &str = "\
download sites | what each supported site can do

> One line per site: what downloads, what needs sign-in, and known limits. Other links are tried as plain files or streams. --json gives [{\"site\",\"notes\"}].";

const PROBE: &str = "\
download probe <link> | what a site offers for a link, as JSON

> Prints the title, formats, streams and subtitles the extractor found, without downloading. Useful when a link does not download the way you expect, and for bug reports.";

const JSON: &str = "\
--json | output for scripts

> With --json, stdout carries only JSON; people-facing messages stay on stderr.

  download <link> --json | one line per event: queued, done, failed, retry, state, each with the download
  download pause 3 --json | {\"event\":\"pause\",\"id\":3}
  download queue --json | {\"jobs\":[…]}
  download history --json | {\"jobs\":[…]}
  download prefs --json | the options
  download sites --json | [{\"site\",\"notes\"}]
  download serve --json | paired, listening, then download events

> A download has id, kind, state, url, title, site, progress (0 to 1), bytes, live, error, files, options, created and updated; a playlist also has items.";

const EXIT: &str = "\
exit codes | what the number after a command means

  0 | everything asked for was done
  1 | a download failed, or a control was refused
  2 | the command was not understood (a bad number, a missing link, an unknown option value)
  75 | the queue folder is in use by another download that did not answer; stop it or use --data DIR
  130 | stopped with Ctrl-C
  141 | the reader of stdout went away, as in download history | head -1";

/// The page for `topic`, or None when there is no such page.
pub fn page(topic: Option<&str>) -> Option<&'static str> {
    Some(match topic {
        None | Some("help") => OVERVIEW,
        Some("get" | "save") => GET,
        Some("paste") => PASTE,
        Some("run") => RUN,
        Some("queue") => QUEUE,
        Some("history") => HISTORY,
        Some("pause" | "resume" | "retry" | "cancel" | "remove" | "now" | "control" | "controls") => CONTROL,
        Some("prefs" | "preferences") => PREFS,
        Some("words" | "options") => WORDS,
        Some("serve" | "phone" | "iphone" | "shortcut") => SERVE,
        Some("sites") => SITES,
        Some("probe") => PROBE,
        Some("json" | "--json") => JSON,
        Some("exit" | "exit-codes" | "codes") => EXIT,
        Some(_) => return None,
    })
}

/// Print a page on stdout, fitted to the terminal.
pub fn print(text: &str) {
    let tty = std::io::stdout().is_terminal();
    let color = tty && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()) && std::env::var("TERM").map_or(true, |t| t != "dumb");
    let width = if tty { columns().clamp(40, 100) } else { 100 };
    use std::io::Write;
    let mut o = std::io::stdout().lock();
    for line in render(text, width, color) {
        if let Err(e) = writeln!(o, "{line}") {
            // `download help | head`: end quietly, as a process killed by SIGPIPE would.
            std::process::exit(if e.kind() == std::io::ErrorKind::BrokenPipe { 141 } else { 1 });
        }
    }
    let _ = o.flush();
}

fn paint(color: bool, code: &str, s: &str) -> String {
    if color && !s.is_empty() { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
}

/// Words of `s` in lines of at most `w` cells (a single longer word gets a line of its own).
fn wrap(s: &str, w: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in s.split_whitespace() {
        let last = lines.last_mut().unwrap();
        if !last.is_empty() && crate::ui::cells(last) + 1 + crate::ui::cells(word) > w {
            lines.push(word.to_string());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    lines
}

pub fn render(text: &str, width: usize, color: bool) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(h) = line.strip_prefix("# ") {
            // "Title  (note)": the note is dim.
            let (title, note) = h.split_once("  ").unwrap_or((h, ""));
            let note = note.trim();
            if note.is_empty() {
                out.push(paint(color, "1", title));
            } else if crate::ui::cells(title) + 2 + crate::ui::cells(note) <= width {
                out.push(format!("{}  {}", paint(color, "1", title), paint(color, "2", note)));
            } else {
                // Too wide: the note goes under the heading.
                out.push(paint(color, "1", title));
                out.extend(wrap(note, width.saturating_sub(2)).into_iter().map(|l| format!("  {}", paint(color, "2", &l))));
            }
        } else if let Some(p) = line.strip_prefix("> ") {
            out.extend(wrap(p, width.saturating_sub(2)).into_iter().map(|l| format!("  {}", paint(color, "2", &l))));
        } else if line.contains(" | ") {
            // A block of rows: line the right column up, and wrap it under itself when narrow.
            let start = i;
            while i < lines.len() && lines[i].contains(" | ") && !lines[i].starts_with("# ") {
                i += 1;
            }
            let rows: Vec<(&str, &str)> = lines[start..i].iter().map(|l| l.split_once(" | ").unwrap()).collect();
            let left = rows.iter().map(|(l, _)| crate::ui::cells(l)).max().unwrap_or(0);
            // The title row of a page stands alone; a very wide left column wraps the right one below it.
            let below = left + 2 + 24 > width;
            let col = if below { 6 } else { left + 2 };
            for (l, r) in rows {
                let room = width.saturating_sub(col).max(20);
                let parts = wrap(r, room);
                // The first line of a page names it: bold, like a heading.
                let bold = |t: &str| if start == 0 { paint(color, "1", t) } else { t.to_string() };
                if below {
                    // Wrap what is typed too, keeping its indent.
                    let indent = l.len() - l.trim_start().len();
                    out.extend(wrap(l, width.saturating_sub(indent)).into_iter().map(|t| format!("{}{}", &l[..indent], bold(&t))));
                    out.extend(parts.iter().map(|p| format!("{}{}", " ".repeat(6), paint(color, "2", p))));
                } else {
                    let pad = " ".repeat(col - crate::ui::cells(l));
                    out.push(format!("{}{pad}{}", bold(l), paint(color, "2", &parts[0])));
                    out.extend(parts[1..].iter().map(|p| format!("{}{}", " ".repeat(col), paint(color, "2", p))));
                }
            }
            continue;
        } else {
            out.push(line.to_string());
        }
        i += 1;
    }
    out.push(String::new());
    out
}

#[cfg(unix)]
fn columns() -> usize {
    let mut w: libc::winsize = unsafe { std::mem::zeroed() };
    if unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut w) } == 0 && w.ws_col > 0 {
        return w.ws_col as usize;
    }
    std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok()).unwrap_or(80)
}

#[cfg(not(unix))]
fn columns() -> usize {
    std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok()).unwrap_or(80)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_page() {
        for c in crate::SUBCOMMANDS {
            assert!(page(Some(c)).is_some(), "no help page for {c}");
        }
        assert!(page(Some("nope")).is_none());
    }

    #[test]
    fn pages_fit_narrow_terminals() {
        for topic in [None, Some("get"), Some("serve"), Some("words"), Some("pause"), Some("exit")] {
            for width in [40, 60, 80, 100] {
                for line in render(page(topic).unwrap(), width, false) {
                    // Only a single word longer than the room (a long link) may run over.
                    let fits = crate::ui::cells(&line) <= width || !line.trim().contains(' ');
                    assert!(fits, "{topic:?} at {width}: {line:?}");
                }
            }
        }
    }

    #[test]
    fn plain_text_has_no_escapes() {
        assert!(render(OVERVIEW, 80, false).iter().all(|l| !l.contains('\x1b')));
        assert!(render(OVERVIEW, 80, true).iter().any(|l| l.contains("\x1b[2m")));
    }
}
