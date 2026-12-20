//! Terminal output in Stash's look: quiet and monochrome, red only for live recordings and failures,
//! progress as a halftone dot bar. Without a terminal on stderr, messages are the plain lines scripts
//! have always seen and nothing is redrawn.

use download_engine::{Job, Kind, Options, State};
use std::collections::HashMap;
use std::io::{IsTerminal, Write};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
pub enum Level {
    Info,
    Warn,
    /// A job failed: red, and counted in the live block's "N failed".
    Fail,
    /// A request was turned away (`download serve`): red, but no job failed, so it is not counted.
    Refused,
}

pub struct Ui {
    /// Redraw a live block on stderr.
    pub tty: bool,
    color: bool,
    utf8: bool,
    pub json: bool,
    live: Mutex<Live>,
}

#[derive(Default)]
struct Live {
    /// Lines of the block now on screen.
    lines: usize,
    frame: usize,
    seen: HashMap<u64, Track>,
    pub saved: usize,
    pub failed: usize,
}

/// Per-job speed, measured from the byte counts between redraws.
struct Track {
    first: Instant,
    bytes: u64,
    at: Instant,
    speed: f64,
}

const BAR: usize = 16;
const STATUS: usize = 22;

impl Ui {
    pub fn new(json: bool) -> Ui {
        let tty = std::io::stderr().is_terminal() && std::env::var("TERM").map_or(true, |t| t != "dumb");
        let color = tty && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
        let utf8 = cfg!(windows)
            || ["LC_ALL", "LC_CTYPE", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).is_some_and(|v| {
                let v = v.to_ascii_lowercase();
                v.contains("utf-8") || v.contains("utf8")
            });
        Ui { tty, color, utf8, json, live: Mutex::default() }
    }

    fn paint(&self, code: &str, s: &str) -> String {
        if self.color && !s.is_empty() { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
    }
    pub fn dim(&self, s: &str) -> String {
        self.paint("2", s)
    }
    pub fn red(&self, s: &str) -> String {
        self.paint("31", s)
    }

    fn clear(&self, live: &mut Live) {
        if live.lines > 0 {
            eprint!("\x1b[{}F\x1b[J", live.lines);
            live.lines = 0;
        }
    }

    /// A status message on stderr; in a terminal, failures are red and the rest is quiet.
    pub fn note(&self, level: Level, text: &str) {
        let mut live = self.live.lock().unwrap();
        if level == Level::Fail {
            live.failed += 1;
        }
        self.clear(&mut live);
        if !self.tty {
            eprintln!("{text}");
        } else {
            match level {
                Level::Fail | Level::Refused => eprintln!("  {} {}", self.red(self.glyph("✕", "x")), self.red(text)),
                Level::Warn => eprintln!("  {text}"),
                Level::Info => eprintln!("  {}", self.dim(text)),
            }
        }
    }

    /// A line on stdout (a saved file's path, or one JSON event).
    pub fn out(&self, line: &str) {
        let mut live = self.live.lock().unwrap();
        self.clear(&mut live);
        let mut o = std::io::stdout().lock();
        let _ = writeln!(o, "{line}");
        let _ = o.flush();
    }

    pub fn saved(&self) {
        self.live.lock().unwrap().saved += 1;
    }

    /// Remove the live block, before exiting.
    pub fn done(&self) {
        self.clear(&mut self.live.lock().unwrap());
    }

    /// Redraw the live block: every running job, then a summary when more is waiting or finished.
    pub fn tick(&self, jobs: &[Job]) {
        if !self.tty {
            return;
        }
        let mut live = self.live.lock().unwrap();
        live.frame += 1;
        let width = width();
        let mut rows: Vec<String> = Vec::new();
        let running: Vec<&Job> = jobs.iter().filter(|j| matches!(j.state, State::Running | State::Downloaded)).collect();
        for j in running.iter().take(8) {
            rows.push(self.row(j, &mut live, width, false));
        }
        let queued = jobs.iter().filter(|j| j.state == State::Queued && j.kind != Kind::Import).count();
        let hidden = running.len().saturating_sub(8);
        if queued + hidden + live.saved + live.failed > 0 && !running.is_empty() {
            let mut parts = vec![format!("{} running", running.len())];
            for (n, what) in [(queued, "queued"), (live.saved, "saved")] {
                if n > 0 {
                    parts.push(format!("{n} {what}"));
                }
            }
            let failed = format!("{} failed", live.failed);
            let plain = parts.join(" · ") + &if live.failed > 0 { format!(" · {failed}") } else { String::new() };
            // On a narrow terminal the summary is cut rather than wrapped, so the redraw stays in place.
            let room = width.saturating_sub(3);
            let line = if live.failed > 0 && cells(&plain) <= room {
                format!("{}{}", self.dim(&format!("  {} · ", parts.join(" · "))), self.red(&failed))
            } else {
                self.dim(&format!("  {}", fit(&plain, room)))
            };
            rows.push(line);
        }
        live.seen.retain(|id, _| running.iter().any(|j| j.id == *id));
        self.clear(&mut live);
        for r in &rows {
            eprintln!("{r}");
        }
        live.lines = rows.len();
    }

    /// The same rows for a one-off `queue` listing (`with_id`), drawn once.
    pub fn table(&self, jobs: &[&Job]) -> Vec<String> {
        let mut live = self.live.lock().unwrap();
        let width = width();
        jobs.iter().map(|j| self.row(j, &mut live, width, true)).collect()
    }

    /// Redraw `lines` in place (for `queue --watch`).
    pub fn redraw(&self, lines: &[String]) {
        let mut live = self.live.lock().unwrap();
        self.clear(&mut live);
        for l in lines {
            eprintln!("{l}");
        }
        live.lines = lines.len();
    }

    fn glyph<'a>(&self, utf8: &'a str, ascii: &'a str) -> &'a str {
        if self.utf8 { utf8 } else { ascii }
    }

    /// `p` of the way through, in braille cells: full cells dense, the edge cell part-filled, the rest a dim dotted track.
    pub fn bar(&self, p: f32) -> String {
        let eighths = (p.clamp(0.0, 1.0) * (BAR * 8) as f32).round() as usize;
        let (full, part) = (eighths / 8, eighths % 8);
        let (fill, levels, track) = if self.utf8 { ("⣿", ["", "⡀", "⣀", "⣄", "⣤", "⣦", "⣶", "⣷"], "⠂") } else { ("#", ["", ".", ".", ":", ":", "=", "=", "#"], ".") };
        let mut s = fill.repeat(full);
        let mut used = full;
        if part > 0 && full < BAR {
            s += levels[part];
            used += 1;
        }
        s + &self.dim(&track.repeat(BAR - used))
    }

    /// No total yet: a small halftone cluster drifts along the dotted track.
    fn shimmer(&self, frame: usize) -> String {
        if !self.utf8 {
            return self.dim(&".".repeat(BAR));
        }
        let head = (frame / 2) % (BAR + 4);
        (0..BAR)
            .map(|i| match head.checked_sub(i) {
                Some(0) | Some(2) => "⣀".to_string(),
                Some(1) => "⣤".to_string(),
                _ => self.dim("⠂"),
            })
            .collect()
    }

    fn row(&self, j: &Job, live: &mut Live, width: usize, with_id: bool) -> String {
        let now = Instant::now();
        let t = live.seen.entry(j.id).or_insert(Track { first: now, bytes: j.bytes, at: now, speed: 0.0 });
        let dt = now.duration_since(t.at).as_secs_f64();
        if dt >= 0.5 {
            let rate = j.bytes.saturating_sub(t.bytes) as f64 / dt;
            t.speed = if t.speed == 0.0 { rate } else { 0.7 * t.speed + 0.3 * rate };
            (t.bytes, t.at) = (j.bytes, now);
        }
        let (speed, elapsed) = (t.speed, now.duration_since(t.first).as_secs());
        let frame = live.frame;
        // (text, visible width) of the status column.
        let pct = |p: f32| format!("{:>3}%", (p * 100.0).floor() as u32);
        let (status, plain): (String, usize) = match j.state {
            State::Running if j.live => {
                let s = format!("{} live  {:02}:{:02}", self.red(self.glyph("●", "*")), elapsed / 60, elapsed % 60);
                (s, 13)
            }
            State::Running => match j.progress {
                Some(p) => (format!("{} {}", self.bar(p), pct(p)), BAR + 5),
                None => (self.shimmer(frame), BAR),
            },
            State::Downloaded => (self.dim("merging"), 7),
            State::Queued => (self.dim("queued"), 6),
            State::Paused => {
                let s = j.progress.map(|p| format!("paused {}", pct(p).trim_start())).unwrap_or("paused".into());
                let n = s.chars().count();
                (self.dim(&s), n)
            }
            State::Failed => (self.red("failed"), 6),
            State::Canceled => (self.dim("canceled"), 8),
            State::Done => ("saved".into(), 5),
        };
        let mut meta = Vec::new();
        if let Some(site) = &j.site {
            meta.push(site.clone());
        }
        if j.bytes > 0 {
            meta.push(size(j.bytes));
        }
        if j.state == State::Running && speed > 1024.0 {
            meta.push(format!("{}/s", size(speed as u64)));
        }
        if j.state == State::Failed && let Some(e) = &j.error {
            meta.push(e.clone());
        }
        let meta = meta.join(" · ");
        let id = if with_id { format!("{:<6}", format!("#{}", j.id)) } else { String::new() };
        let title = j.title.clone().unwrap_or_else(|| j.url.clone());
        let title = match (j.index, j.parent) {
            (Some(i), Some(_)) => format!("{i:02} {title}"),
            _ => title,
        };
        let fixed = 2 + id.len() + STATUS + 2;
        let room = width.saturating_sub(fixed + 1);
        // The title gets what is left after up to 32 cells of detail, but never fewer than 16.
        let want = cells(&meta).min(32);
        let (title_w, meta_w) = if room >= 16 + 2 + want { (room - 2 - want, want) } else { (room, 0) };
        let title = fit(&title, title_w);
        let pad_title = title_w.saturating_sub(cells(&title));
        let meta = if meta_w == 0 { String::new() } else {
            let m = fit(&meta, meta_w);
            if j.state == State::Failed { self.red(&m) } else { self.dim(&m) }
        };
        let id = self.dim(&id);
        let gap = " ".repeat(STATUS.saturating_sub(plain));
        if meta.is_empty() {
            format!("  {id}{status}{gap}  {title}")
        } else {
            format!("  {id}{status}{gap}  {title}{}  {meta}", " ".repeat(pad_title))
        }
    }

    pub fn options(&self, o: &Options) -> String {
        describe(o).join(" · ")
    }
}

/// What the options mean, in the words the parser accepts.
pub fn describe(o: &Options) -> Vec<String> {
    let mut v = vec![if o.mode == download_engine::Mode::Audio { "audio".to_string() } else { "video".to_string() }];
    v.push(o.max_height.map_or("best".into(), |h| format!("up to {h}p")));
    if o.compat {
        v.push("compatible".into());
    }
    if !o.subtitles {
        v.push("no subtitles".into());
    }
    match o.playlist {
        Some(true) => v.push("whole playlist".into()),
        Some(false) => v.push("single item".into()),
        None => {}
    }
    v
}

pub fn size(b: u64) -> String {
    const K: f64 = 1024.0;
    let b = b as f64;
    if b < K { format!("{b} B") } else if b < K * K { format!("{:.0} KB", b / K) } else if b < K * K * K { format!("{:.1} MB", b / K / K) } else { format!("{:.2} GB", b / K / K / K) }
}

/// Seconds ago as "40s", "12m", "3h", "5d".
pub fn age(then: u64) -> String {
    let s = download_engine::jobs::now().saturating_sub(then);
    match s {
        0..60 => format!("{s}s"),
        60..3600 => format!("{}m", s / 60),
        3600..86400 => format!("{}h", s / 3600),
        _ => format!("{}d", s / 86400),
    }
}

// shortcut: East Asian wide characters and common emoji count as two cells, combining marks as one; use a width table if titles misalign.
fn cell(c: char) -> usize {
    let c = c as u32;
    let wide = matches!(c, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1F64F | 0x1F900..=0x1F9FF | 0x20000..=0x3FFFD);
    if wide { 2 } else { 1 }
}

pub fn cells(s: &str) -> usize {
    s.chars().map(cell).sum()
}

/// `s` cut to `w` terminal cells, ending in "…" when cut; control characters become spaces.
pub fn fit(s: &str, w: usize) -> String {
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if cells(&s) <= w {
        return s;
    }
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        if used + cell(c) + 1 > w {
            break;
        }
        used += cell(c);
        out.push(c);
    }
    if w > 0 { out + "…" } else { out }
}

#[cfg(unix)]
fn width() -> usize {
    let mut w: libc::winsize = unsafe { std::mem::zeroed() };
    if unsafe { libc::ioctl(2, libc::TIOCGWINSZ, &mut w) } == 0 && w.ws_col > 0 {
        return w.ws_col as usize;
    }
    std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok()).unwrap_or(80)
}

#[cfg(not(unix))]
fn width() -> usize {
    std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok()).unwrap_or(80)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain() -> Ui {
        Ui { tty: false, color: false, utf8: true, json: false, live: Mutex::default() }
    }

    #[test]
    fn bar_fills_in_eighths_and_keeps_its_width() {
        let ui = plain();
        for p in [0.0, 0.01, 0.37, 0.5, 0.99, 1.0, 1.5] {
            assert_eq!(ui.bar(p).chars().count(), BAR, "{p}");
        }
        assert_eq!(ui.bar(0.5), format!("{}{}", "⣿".repeat(8), "⠂".repeat(8)));
        assert_eq!(ui.bar(1.0), "⣿".repeat(BAR));
        assert!(ui.bar(0.03).starts_with("⣤"), "{}", ui.bar(0.03)); // 3.84 of 128 eighths rounds to 4
    }

    #[test]
    fn fit_cuts_by_cells() {
        assert_eq!(fit("abcdef", 4), "abc…");
        assert_eq!(fit("abc", 4), "abc");
        assert_eq!(cells(&fit("日本語のタイトル", 7)), 7);
        assert_eq!(fit("a\nb", 5), "a b");
    }

    #[test]
    fn rows_fit_the_terminal() {
        let ui = plain();
        let mut live = Live::default();
        let mut j: Job = serde_json::from_value(serde_json::json!({
            "id": 7, "kind": "download", "url": "https://example.com/v", "options": {}, "state": "running",
            "title": "一二三四五六七八九十 a very long title that keeps going and going", "site": "YouTube", "folder": null,
            "index": null, "parent": null, "created": 0, "updated": 0, "progress": 0.42, "bytes": 123456789,
            "error": null, "attempts": 0, "formats": [], "output": null, "results": []
        }))
        .unwrap();
        for w in [40, 60, 80, 120] {
            assert!(cells(&ui.row(&j, &mut live, w, true)) < w, "{w}");
        }
        j.live = true;
        assert!(ui.row(&j, &mut live, 80, false).contains("● live"));
    }
}
