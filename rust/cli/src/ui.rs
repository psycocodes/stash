//! What a person sees while things download, and the queue and history listings, as laid out in
//! docs/UX-GUIDE.md section 4. Without a terminal on stderr, messages are the plain lines scripts
//! have always seen and nothing is redrawn. Nothing here wraps: lines are cut to the terminal.

use crate::style::{Style, cells, pad, size_of, visible, wrap};
use stash_engine::{ErrorCode, Items, Job, Kind, Mode, Options, Stage, State};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{IsTerminal, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
pub enum Level {
    Info,
    Warn,
    /// Something went wrong that is not a job's own failure.
    Fail,
    /// A request was turned away (`stash serve`).
    Refused,
}

pub struct Ui {
    /// Redraw a live block on stderr.
    pub tty: bool,
    pub err: Style,
    pub json: bool,
    /// `stash serve` in a terminal: saved files are log lines, not paths on stdout.
    pub serve_log: AtomicBool,
    /// Where files go, as shown to a person.
    folder: String,
    live: Mutex<Live>,
}

#[derive(Default)]
struct Live {
    /// Lines of the block now on screen, as written.
    drawn: Vec<String>,
    width: usize,
    frame: usize,
    seen: HashMap<u64, Track>,
    /// Top-level jobs this run has worked on: one of them alone gets the roomy view.
    mine: BTreeSet<u64>,
    /// Playlists whose summary line has been printed.
    summed: HashSet<u64>,
    saved: usize,
    failed: usize,
    /// One download or one playlist may take the whole block (`run`, not `serve`).
    solo: bool,
}

/// Per-job speed, measured from the byte counts between redraws.
struct Track {
    first: Instant,
    bytes: u64,
    at: Instant,
    speed: f64,
}

/// What the job is doing: the contract's `stage`, in the guide's words.
fn stage(j: &Job) -> &'static str {
    match j.stage {
        Some(Stage::Details) => "details",
        Some(Stage::Video) => "picture",
        Some(Stage::Audio) => "sound",
        Some(Stage::Joining) => "joining",
        Some(Stage::Saving) => "saving",
        None => "",
    }
}

/// The guide's words for an error code, and the one thing to do about it.
pub fn explain(code: Option<ErrorCode>, error: &str) -> (String, &'static str) {
    use ErrorCode::*;
    let (words, action) = match code {
        None => return (error.to_string(), "retry"),
        Some(Refused) => ("The site refused the download. This often passes. Try again in a few minutes.", "retry"),
        Some(BotCheck) => ("YouTube asked for a sign-in check. This often passes. Try again in a few minutes.", "retry"),
        Some(Removed) => ("This was removed from the site, or the link is wrong.", "remove"),
        Some(SignIn) => ("The site only shows this to people who are signed in. stash cannot sign in.", "remove"),
        Some(Region) => ("The site does not show this in your country.", "remove"),
        Some(Network) => ("The connection dropped. What was downloaded is kept.", "retry"),
        Some(DiskFull) => ("There is not enough space left. Free some up, then try again. What was downloaded is kept.", "retry"),
        Some(FolderLost) => ("stash can no longer open the folder it saves to. Choose it again to carry on.", "out"),
        Some(Unsupported) => ("stash does not support this link.", "remove"),
        Some(Empty) => ("Nothing to save in this playlist", "remove"),
        Some(Internal) => ("Something went wrong in stash.", "retry"),
    };
    (words.to_string(), action)
}

fn hint(action: &str, id: u64) -> String {
    match action {
        "out" => "Use --out to pick another folder.".into(),
        a => format!("stash {a} {id}"),
    }
}

/// The link without its scheme, for where there is no title yet.
pub fn bare(url: &str) -> &str {
    let u = url.split_once("://").map_or(url, |(_, r)| r);
    u.strip_prefix("www.").unwrap_or(u)
}

fn host(url: &str) -> &str {
    bare(url).split(['/', '?', '#']).next().unwrap_or("")
}

fn title(j: &Job) -> String {
    let t = j.title.clone().unwrap_or_else(|| bare(&j.url).to_string());
    // Playlist titles carry a count, which the playlist lines state themselves.
    match (j.kind, t.rfind(" (")) {
        (Kind::Playlist, Some(i)) if t.ends_with(" items)") => t[..i].to_string(),
        _ => t,
    }
}

fn numbered(j: &Job) -> String {
    match (j.index, j.parent) {
        (Some(i), Some(_)) => format!("{i:02} {}", title(j)),
        _ => title(j),
    }
}

fn quality(o: &Options) -> String {
    match (o.mode, o.max_height) {
        (Mode::Audio, _) => "audio".into(),
        (_, Some(h)) => format!("{h}p"),
        (_, None) => "best quality".into(),
    }
}

pub fn home(p: &str) -> String {
    match std::env::var("HOME") {
        Ok(h) if h.len() > 1 && (p == h || p.starts_with(&format!("{h}/"))) => format!("~{}", &p[h.len()..]),
        _ => p.to_string(),
    }
}

pub fn size(b: u64) -> String {
    const K: f64 = 1024.0;
    let b = b as f64;
    let one = |v: f64, unit: &str| {
        let n = if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") };
        format!("{} {unit}", n.strip_suffix(".0").unwrap_or(&n))
    };
    if b < K {
        format!("{b} B")
    } else if b < K * K {
        format!("{:.0} KB", b / K)
    } else if b < K * K * K {
        one(b / K / K, "MB")
    } else {
        one(b / K / K / K, "GB")
    }
}

/// Seconds as "0:32" or "1:02:03".
fn clock(s: u64) -> String {
    if s < 3600 { format!("{}:{:02}", s / 60, s % 60) } else { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) }
}

pub fn ago(seconds: u64) -> String {
    match seconds {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", seconds / 60),
        3600..86400 => format!("{} h ago", seconds / 3600),
        86400..172800 => "yesterday".into(),
        _ => format!("{} days ago", seconds / 86400),
    }
}

/// Local time of day, for the server's log.
fn time_of_day() -> String {
    let now = stash_engine::jobs::now();
    #[cfg(unix)]
    unsafe {
        let t = now as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        if !libc::localtime_r(&t, &mut tm).is_null() {
            return format!("{:02}:{:02}", tm.tm_hour, tm.tm_min);
        }
    }
    format!("{:02}:{:02}", now / 3600 % 24, now / 60 % 60)
}

fn pct(p: f32) -> String {
    format!("{}%", (p.clamp(0.0, 1.0) * 100.0).floor() as u32)
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn bytes_on_disk(files: &[String]) -> u64 {
    files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum()
}

fn items(jobs: &[Job], id: u64) -> Vec<&Job> {
    jobs.iter().filter(|c| c.parent == Some(id)).collect()
}

fn count(items: &[&Job], s: State) -> usize {
    items.iter().filter(|j| j.state == s).count()
}

fn over(s: State) -> bool {
    matches!(s, State::Done | State::Failed | State::Canceled)
}

impl Ui {
    pub fn new(json: bool, out: &std::path::Path) -> Ui {
        let tty = std::io::stderr().is_terminal() && std::env::var("TERM").map_or(true, |t| t != "dumb");
        let full = std::fs::canonicalize(out).unwrap_or_else(|_| out.to_path_buf());
        Ui { tty, err: Style::stderr(), json, serve_log: AtomicBool::new(false), folder: home(&full.to_string_lossy()), live: Mutex::default() }
    }

    /// Start counting afresh, for a `run` or for the next round of the prompt.
    pub fn begin(&self) {
        *self.live.lock().unwrap() = Live { solo: true, ..Live::default() };
    }

    /// Take the block off the screen. Where the terminal got narrower since it was drawn, its lines
    /// have rewrapped, so count the rows they take now.
    fn clear(&self, live: &mut Live) {
        if !live.drawn.is_empty() {
            let w = size_of(2).0.max(1);
            let rows: usize = live.drawn.iter().map(|l| visible(l).max(1).div_ceil(w)).sum();
            eprint!("\x1b[{rows}F\x1b[J");
            live.drawn.clear();
        }
    }

    /// Replace the block, only if a line or the width changed. The cursor is hidden only while a
    /// frame is written, so no way of dying can leave it hidden.
    fn draw(&self, live: &mut Live, mut rows: Vec<String>) {
        let (width, height) = size_of(2);
        rows.truncate(height.saturating_sub(1).max(1));
        if rows == live.drawn && width == live.width {
            return;
        }
        let mut frame = String::from("\x1b[?25l");
        if !live.drawn.is_empty() {
            let w = width.max(1);
            let up: usize = live.drawn.iter().map(|l| visible(l).max(1).div_ceil(w)).sum();
            frame += &format!("\x1b[{up}F\x1b[J");
        }
        for r in &rows {
            frame += r;
            frame += "\n";
        }
        frame += "\x1b[?25h";
        eprint!("{frame}");
        (live.drawn, live.width) = (rows, width);
    }

    /// Lines for a person, above the live block.
    fn above(&self, live: &mut Live, lines: &[String]) {
        self.clear(live);
        for l in lines {
            eprintln!("{l}");
        }
    }

    /// A status message on stderr.
    pub fn note(&self, level: Level, text: &str) {
        let mut live = self.live.lock().unwrap();
        let s = &self.err;
        let text = s.plain(text);
        let line = if !self.tty {
            text
        } else {
            let room = size_of(2).0.saturating_sub(5);
            let text = s.fit(&text, room);
            match level {
                Level::Fail | Level::Refused => format!("  {} {text}", s.alert(s.glyph("✕", "x"))),
                Level::Warn => format!("  {text}"),
                Level::Info => format!("  {}", s.dim(&text)),
            }
        };
        self.above(&mut live, &[line]);
    }

    /// A line on stdout (a saved file's path, or one JSON event).
    pub fn out(&self, line: &str) {
        let mut live = self.live.lock().unwrap();
        self.clear(&mut live);
        let mut o = std::io::stdout().lock();
        let _ = writeln!(o, "{line}");
        let _ = o.flush();
    }

    /// Lines as given on stderr.
    pub fn say(&self, lines: &[String]) {
        self.above(&mut self.live.lock().unwrap(), lines);
    }

    /// A link that was left out.
    pub fn skipped(&self, link: &str, why: &str) {
        let s = &self.err;
        let line = if self.tty {
            let room = size_of(2).0.saturating_sub(5 + 10 + cells(why));
            format!("  {} skipped {}, {why}", s.alert(s.glyph("✕", "x")), s.fit(bare(link), room.max(12)))
        } else {
            format!("skipped {}, {why}", bare(link))
        };
        self.say(&[line]);
    }

    /// One line of the server's log: `09:14  phone     stashed 1   …`.
    pub fn log(&self, who: &str, what: &str, detail: &str, alert: bool) {
        let s = &self.err;
        let width = size_of(2).0;
        // A narrow terminal drops the time and the column padding, so there is room for the detail.
        let (head, what) = if width < 48 {
            (format!("  {who} "), if what.is_empty() { String::new() } else { format!("{what} ") })
        } else {
            (format!("  {}  {}", time_of_day(), pad(who, 10)), if what.is_empty() { String::new() } else { pad(what, 12) })
        };
        let room = width.saturating_sub(1 + cells(&head) + cells(&what));
        let detail = s.fit(&s.plain(detail), room);
        let what = if alert { s.alert(&what) } else { what };
        self.say(&[s.fit_painted(format!("{head}{what}{detail}"), width)]);
    }

    /// A download was saved. In a terminal it prints once; scripts get the paths from the caller.
    /// `kept` says why a GIF stayed an MP4.
    pub fn finished(&self, j: &Job, files: &[String], kept: Option<&str>) {
        let mut live = self.live.lock().unwrap();
        live.saved += 1;
        if !self.tty || self.json {
            return;
        }
        if self.serve_log.load(Ordering::Relaxed) {
            drop(live);
            for f in files {
                self.log("saved", "", file_name(f), false);
            }
            return;
        }
        let s = &self.err;
        let width = size_of(2).0;
        let took = live.seen.get(&j.id).map_or_else(|| stash_engine::jobs::now().saturating_sub(j.created), |t| t.first.elapsed().as_secs());
        let gif = files.iter().any(|f| f.to_ascii_lowercase().ends_with(".gif"));
        let tail = if let Some(kept) = kept {
            kept.to_string()
        } else if gif {
            "saved as GIF".to_string()
        } else if width >= 64 {
            format!("{} in {}", size(bytes_on_disk(files)), clock(took))
        } else {
            String::new()
        };
        let room = width.saturating_sub(5 + if tail.is_empty() { 0 } else { 3 + cells(&tail) });
        let mut line = format!("  {} {}", s.glyph("✓", "+"), s.fit(&title(j), room));
        if !tail.is_empty() {
            line = format!("{line}   {}", s.dim(&tail));
        }
        self.above(&mut live, &[s.fit_painted(line, width)]);
    }

    /// A download failed: what happened, then the one thing to do.
    pub fn failed(&self, j: &Job, error: &str) {
        let mut live = self.live.lock().unwrap();
        live.failed += 1;
        let s = &self.err;
        let code = j.error_code;
        let (words, action) = explain(code, error);
        let words = s.plain(&words);
        let lines = if !self.tty {
            let detail = if code == Some(ErrorCode::Internal) { format!(" {}", s.plain(error)) } else { String::new() };
            vec![format!("#{} failed: {words}{detail}", j.id)]
        } else {
            let width = size_of(2).0;
            let room = width.saturating_sub(5);
            let mark = s.alert(s.glyph("✕", "x"));
            if code == Some(ErrorCode::Empty) {
                vec![format!("  {mark} {}", s.fit(&words, room))]
            } else {
                let id = format!("#{}", j.id);
                let mut v = vec![format!("  {mark} {id} {}", s.fit(&title(j), room.saturating_sub(cells(&id) + 1)))];
                v.extend(wrap(&words, room).into_iter().map(|l| format!("    {l}")));
                if code == Some(ErrorCode::Internal) {
                    v.extend(wrap(&s.plain(error), room).into_iter().map(|l| format!("    {}", s.dim(&l))));
                }
                v.extend(wrap(&hint(action, j.id), room).into_iter().map(|l| format!("    {l}")));
                v
            }
        };
        self.above(&mut live, &lines);
    }

    /// The closing line of a playlist, once none of its items is left to run.
    pub fn playlist_over(&self, id: u64, jobs: &[Job]) {
        if !self.tty || self.json {
            return;
        }
        let Some(p) = jobs.iter().find(|j| j.id == id && j.kind == Kind::Playlist) else { return };
        if !matches!(p.state, State::Done | State::Failed) {
            return;
        }
        let mut live = self.live.lock().unwrap();
        if !live.summed.insert(id) {
            return;
        }
        let s = &self.err;
        let width = size_of(2).0;
        let Items { total, saved, failed } = p.items.unwrap_or_default();
        let (mark, tail) = if failed == 0 {
            (s.glyph("✓", "+").to_string(), format!("{saved} saved"))
        } else {
            (s.alert(s.glyph("✕", "x")), format!("{saved} of {total} saved, {failed} failed"))
        };
        let room = width.saturating_sub(8 + cells(&tail));
        let mut lines = vec![s.fit_painted(format!("  {mark} {}   {tail}", s.fit(&title(p), room.max(8))), width)];
        if failed > 0 {
            lines.push(format!("    {}", hint("retry", id)));
        }
        self.above(&mut live, &lines);
    }

    /// Remove the live block, before exiting.
    pub fn done(&self) {
        self.clear(&mut self.live.lock().unwrap());
    }

    /// Redraw the live block. `jobs` is read under the screen's lock, so a finished job cannot be
    /// drawn again after its closing line.
    pub fn tick(&self, jobs: impl FnOnce() -> Vec<Job>) {
        if !self.tty {
            return;
        }
        let mut live = self.live.lock().unwrap();
        let rows = self.frame(&mut live, &jobs(), size_of(2).0);
        self.draw(&mut live, rows);
    }

    fn frame(&self, live: &mut Live, jobs: &[Job], width: usize) -> Vec<String> {
        live.frame += 1;
        let now = Instant::now();
        for j in jobs.iter().filter(|j| j.kind != Kind::Import) {
            if matches!(j.state, State::Queued | State::Running | State::Downloaded) {
                live.mine.insert(j.parent.unwrap_or(j.id));
            }
            if matches!(j.state, State::Running | State::Downloaded) {
                let t = live.seen.entry(j.id).or_insert(Track { first: now, bytes: j.bytes, at: now, speed: 0.0 });
                let dt = now.duration_since(t.at).as_secs_f64();
                if dt >= 0.5 {
                    let rate = j.bytes.saturating_sub(t.bytes) as f64 / dt;
                    t.speed = if t.speed == 0.0 { rate } else { 0.7 * t.speed + 0.3 * rate };
                    (t.bytes, t.at) = (j.bytes, now);
                }
            }
        }
        let alone = (live.solo && live.mine.len() == 1).then(|| live.mine.first().copied()).flatten();
        match alone.and_then(|id| jobs.iter().find(|j| j.id == id)) {
            Some(j) if j.kind == Kind::Playlist => self.playlist(live, j, jobs, width),
            Some(j) => self.one(live, j, width),
            None => self.several(live, jobs, width),
        }
    }

    fn bar_or_drift(&self, p: Option<f32>, frame: usize, n: usize) -> String {
        match p {
            Some(p) => self.err.bar(p, n),
            None => self.err.drift(frame, n),
        }
    }

    /// The one download of a run: title, where it goes, a wide bar and what it is doing.
    fn one(&self, live: &Live, j: &Job, width: usize) -> Vec<String> {
        if !matches!(j.state, State::Running | State::Downloaded) {
            return Vec::new();
        }
        let s = &self.err;
        let room = width.saturating_sub(3);
        let t = live.seen.get(&j.id);
        let speed = t.map_or(0.0, |t| t.speed);
        if width < 30 {
            let p = j.progress.map_or(String::new(), |p| format!("{}  ", pct(p)));
            return vec![format!("  {p}{}", s.fit(&title(j), room.saturating_sub(cells(&p))))];
        }
        let folder = match &j.folder {
            Some(f) => format!("{}/{f}", self.folder),
            None => self.folder.clone(),
        };
        let mut lines = vec![
            format!("  {}", s.bold(&s.fit(&title(j), room))),
            format!("  {}", s.dim(&s.fit(&format!("{}, {}, to {folder}", host(&j.url), quality(&j.options)), room))),
            String::new(),
        ];
        let n = if width < 48 { 8 } else { 40.min(width - 8) };
        let progress = j.progress.filter(|_| !j.live);
        lines.push(match progress {
            Some(p) => format!("  {} {:>4}", s.bar(p, n), pct(p)),
            None => format!("  {}", s.drift(live.frame, n)),
        });
        let mut parts = Vec::new();
        if !stage(j).is_empty() {
            parts.push(stage(j).to_string());
        }
        if j.live {
            parts.push(format!("{} live {}", s.alert(s.glyph("●", "*")), clock(t.map_or(0, |t| t.first.elapsed().as_secs()))));
        }
        // The total is worked out from the share done; with segments it is an estimate.
        let total = progress.filter(|p| *p > 0.01 && *p < 1.0).map(|p| (j.bytes as f64 / p as f64) as u64);
        if width >= 64 && j.bytes > 0 {
            parts.push(match total {
                Some(all) => format!("{} of {}", size(j.bytes), size(all)),
                None => format!("{} so far", size(j.bytes)),
            });
            if j.state == State::Running && speed > 1024.0 {
                parts.push(format!("{}/s", size(speed as u64)));
            }
        }
        if let Some(all) = total.filter(|_| speed > 1024.0 && j.state == State::Running) {
            parts.push(format!("{} left", clock((all.saturating_sub(j.bytes) as f64 / speed) as u64)));
        }
        lines.push(s.fit_painted(format!("  {}", parts.join("   ")), width.saturating_sub(1)));
        lines
    }

    fn playlist(&self, live: &Live, p: &Job, jobs: &[Job], width: usize) -> Vec<String> {
        let all = items(jobs, p.id);
        let running: Vec<&Job> = all.iter().filter(|j| matches!(j.state, State::Running | State::Downloaded)).copied().collect();
        if running.is_empty() && !all.iter().any(|j| j.state == State::Queued) {
            return Vec::new();
        }
        let s = &self.err;
        let room = width.saturating_sub(3);
        let Items { total, saved, failed } = p.items.unwrap_or_default();
        let share = (saved + failed) as f32 / total.max(1) as f32;
        let mut lines = Vec::new();
        if width >= 30 {
            let folder = all.first().and_then(|j| j.folder.as_ref()).map_or(self.folder.clone(), |f| format!("{}/{f}", self.folder));
            let n = if width < 48 { 8 } else { 40.min(width - 12) };
            lines.push(format!("  {}", s.bold(&s.fit(&title(p), room))));
            lines.push(format!("  {}", s.dim(&s.fit(&format!("{}, playlist, to {folder}", host(&p.url)), room))));
            lines.push(String::new());
            lines.push(format!("  {}  {saved} of {total}", s.bar(share, n)));
        } else {
            lines.push(format!("  {saved}/{total}  {}", s.fit(&title(p), room.saturating_sub(10))));
        }
        lines.extend(running.iter().take(8).map(|j| self.row(live, j, width)));
        if running.len() > 8 {
            lines.push(format!("  {}", s.dim(&format!("and {} more", running.len() - 8))));
        }
        lines.push(self.summary(running.len(), count(&all, State::Queued), 0, failed as usize, width));
        lines
    }

    fn several(&self, live: &Live, jobs: &[Job], width: usize) -> Vec<String> {
        let running: Vec<&Job> = jobs.iter().filter(|j| matches!(j.state, State::Running | State::Downloaded) && j.kind == Kind::Download).collect();
        if running.is_empty() {
            return Vec::new();
        }
        let queued = jobs.iter().filter(|j| j.state == State::Queued && j.kind == Kind::Download).count();
        let mut lines: Vec<String> = running.iter().take(8).map(|j| self.row(live, j, width)).collect();
        if running.len() > 8 {
            lines.push(format!("  {}", self.err.dim(&format!("and {} more", running.len() - 8))));
        }
        lines.push(self.summary(running.len(), queued, live.saved, live.failed, width));
        lines
    }

    fn summary(&self, running: usize, waiting: usize, saved: usize, failed: usize, width: usize) -> String {
        let s = &self.err;
        let mut parts = vec![format!("{running} running")];
        for (n, what) in [(waiting, "waiting"), (saved, "saved"), (failed, "failed")] {
            if n > 0 {
                parts.push(format!("{n} {what}"));
            }
        }
        let line = s.fit(&parts.join(", "), width.saturating_sub(3));
        let tail = format!("{failed} failed");
        match line.strip_suffix(&tail).filter(|_| failed > 0) {
            Some(head) => format!("  {}{}", s.dim(head), s.alert(&tail)),
            None => format!("  {}", s.dim(&line)),
        }
    }

    /// One running job: bar, share, title, size and speed.
    fn row(&self, live: &Live, j: &Job, width: usize) -> String {
        let s = &self.err;
        let t = live.seen.get(&j.id);
        let name = numbered(j);
        if width < 30 {
            let p = j.progress.filter(|_| !j.live).map_or_else(|| "  - ".into(), |p| format!("{:>4}", pct(p)));
            return format!("  {p}  {}", s.fit(&name, width.saturating_sub(9)));
        }
        let n = if width < 48 { 8 } else { 16 };
        let status = if j.live {
            format!("{} live  {}", s.alert(s.glyph("●", "*")), clock(t.map_or(0, |t| t.first.elapsed().as_secs())))
        } else if j.state == State::Downloaded {
            s.dim(stage(j))
        } else {
            match j.progress {
                Some(p) => format!("{} {:>4}", s.bar(p, n), pct(p)),
                None => self.bar_or_drift(None, live.frame, n),
            }
        };
        let status = pad(&status, n + 5);
        let gap = if width >= 64 { 3 } else { 2 };
        let used = 2 + visible(&status) + gap;
        let meta = (width >= 64).then(|| {
            let bytes = if j.bytes > 0 { size(j.bytes) } else { String::new() };
            let speed = t.map(|t| t.speed).filter(|v| *v > 1024.0 && j.state == State::Running).map_or(String::new(), |v| format!("{}/s", size(v as u64)));
            format!("{bytes:>7}   {speed:>9}")
        });
        let title_w = width.saturating_sub(1 + used + meta.as_ref().map_or(0, |m| 3 + cells(m)));
        let name = s.fit(&name, title_w);
        match meta {
            Some(m) => format!("  {status}{}{}   {}", " ".repeat(gap), pad(&name, title_w), s.dim(&m)),
            None => format!("  {status}{}{name}", " ".repeat(gap)),
        }
    }

    /// `stash queue`: one row per unfinished download, playlists as one row. `width` 0 is a pipe:
    /// words only, nothing cut.
    pub fn queue(&self, s: &Style, width: usize, jobs: &[Job]) -> Vec<String> {
        let open = |j: &Job| !matches!(j.state, State::Done | State::Canceled);
        let mut rows: Vec<&Job> = jobs
            .iter()
            .filter(|j| j.parent.is_none() && match j.kind {
                Kind::Download => open(j),
                Kind::Playlist => open(j) || j.items.is_some_and(|i| i.failed > 0),
                Kind::Import => false,
            })
            .collect();
        rows.sort_by_key(|j| (j.state == State::Failed, j.id));
        if rows.is_empty() {
            return vec![s.dim("  Nothing in the queue.")];
        }
        let live = self.live.lock().unwrap();
        rows.iter().map(|j| self.queue_row(&live, s, width, j)).collect()
    }

    fn queue_row(&self, live: &Live, s: &Style, width: usize, j: &Job) -> String {
        let piped = width == 0;
        let t = live.seen.get(&j.id);
        let speed = t.map(|t| t.speed).filter(|v| *v > 1024.0).map(|v| format!("{}/s", size(v as u64)));
        let n = if width < 48 { 8 } else { 16 };
        let cross = s.alert(s.glyph("✕", "x"));
        let status;
        let mut right = host(&j.url).to_string();
        if j.kind == Kind::Playlist {
            let Items { total, saved, failed } = j.items.unwrap_or_default();
            let share = (saved + failed) as f32 / total.max(1) as f32;
            let of = format!("{saved}/{total}");
            status = if piped || width < 30 { of } else { format!("{} {of:>5}", s.bar(share, n)) };
            right = if failed > 0 { format!("playlist, {failed} failed") } else { "playlist".into() };
        } else {
            match j.state {
                State::Running if j.live => {
                    status = if piped { "live".into() } else { format!("{} live  {}", s.alert(s.glyph("●", "*")), clock(t.map_or(0, |t| t.first.elapsed().as_secs()))) };
                }
                State::Running => {
                    let p = j.progress.map(pct);
                    status = match (&j.progress, &p) {
                        (_, Some(p)) if piped => format!("running {p}"),
                        (_, Some(p)) if width < 30 => p.clone(),
                        (Some(v), Some(p)) => format!("{}  {p:>3}", s.bar(*v, n)),
                        _ if piped || width < 30 => "running".into(),
                        _ => s.drift(live.frame, n),
                    };
                    if j.bytes > 0 && width >= 64 {
                        right = format!("{}   {}", size(j.bytes), speed.unwrap_or_default()).trim_end().to_string();
                    }
                }
                State::Downloaded => status = stage(j).into(),
                State::Queued => status = "waiting".into(),
                State::Paused => {
                    status = j.progress.map_or("paused".into(), |p| format!("paused {}", pct(p)));
                    if j.bytes > 0 && (width >= 64 || piped) {
                        right = format!("{right}, {}", size(j.bytes));
                    }
                }
                State::Failed => {
                    status = if piped { "failed".into() } else { format!("{cross} failed") };
                    right = hint(explain(j.error_code, "").1, j.id);
                }
                State::Done => status = "saved".into(),
                State::Canceled => status = "canceled".into(),
            }
        }
        let id = format!("#{}", j.id);
        if piped {
            return format!("{id}  {status}  {}  {right}", s.fit(&title(j), usize::MAX));
        }
        if width < 30 {
            let head = format!("  {id} {status}");
            let room = width.saturating_sub(2 + visible(&head));
            return s.fit_painted(format!("{head} {}", s.fit(&title(j), room)), width);
        }
        let head = format!("  {}{}", pad(&id, 5), pad(&status, n + 8));
        let used = visible(&head);
        let right_w = cells(&right);
        let room = width.saturating_sub(1 + used);
        if room >= 14 + 2 + right_w {
            let title_w = (room - 2 - right_w).min(48);
            format!("{head}{}  {}", pad(&s.fit(&title(j), title_w), title_w), s.dim(&right))
        } else {
            s.fit_painted(format!("{head}{}", s.fit(&title(j), room)), width)
        }
    }

    /// `stash history`: finished entries, newest first, a playlist as one. `width` 0 is a pipe.
    pub fn history(&self, s: &Style, width: usize, jobs: &[Job], limit: usize) -> Vec<String> {
        let mut entries: Vec<(u64, &Job, Vec<&Job>)> = jobs
            .iter()
            .filter(|j| j.parent.is_none())
            .filter_map(|j| {
                let all = items(jobs, j.id);
                if j.kind == Kind::Playlist && !all.is_empty() {
                    let when = all.iter().map(|c| c.updated).max().unwrap_or(j.updated);
                    all.iter().all(|c| over(c.state)).then_some((when, j, all))
                } else {
                    over(j.state).then_some((j.updated, j, all))
                }
            })
            .collect();
        entries.sort_by_key(|(when, j, _)| std::cmp::Reverse((*when, j.id)));
        entries.truncate(limit);
        if entries.is_empty() {
            return vec![s.dim("  Nothing saved yet.")];
        }
        entries.iter().flat_map(|(when, j, all)| self.history_entry(s, width, *when, j, all)).collect()
    }

    fn history_entry(&self, s: &Style, width: usize, when: u64, j: &Job, all: &[&Job]) -> Vec<String> {
        let piped = width == 0;
        let w = if piped { usize::MAX } else { width.min(96) };
        let cross = s.alert(s.glyph("✕", "x"));
        let tick = s.glyph("✓", "+").to_string();
        let group: Vec<&Job> = if all.is_empty() { vec![j] } else { all.to_vec() };
        let files: Vec<String> = group.iter().flat_map(|c| c.results.clone()).collect();
        let saved = count(&group, State::Done);
        let failed = count(&group, State::Failed);
        let playlist = j.kind == Kind::Playlist;
        let (mark, word, mut name) = if playlist && saved > 0 {
            let of = if saved == group.len() { format!("{saved} saved") } else { format!("{saved} of {} saved", group.len()) };
            let bad = if failed > 0 { format!(", {failed} failed") } else { String::new() };
            (tick, "saved", format!("{}, {of}{bad}", title(j)))
        } else if j.state == State::Failed || (playlist && failed > 0) {
            (cross, "failed", title(j))
        } else if j.state == State::Canceled || (playlist && saved == 0) {
            (s.glyph("–", "-").to_string(), "canceled", title(j))
        } else {
            let more = if files.len() > 1 { format!(" and {} more", files.len() - 1) } else { String::new() };
            (tick, "saved", files.first().map_or_else(|| title(j), |f| format!("{}{more}", file_name(f))))
        };
        let bytes = bytes_on_disk(&files);
        let age = ago(stash_engine::jobs::now().saturating_sub(when));
        let mut meta = vec![format!("#{}", j.id)];
        if bytes > 0 {
            meta.push(size(bytes));
        }
        meta.push(age);
        let meta = meta.join(", ");

        let mut lines = Vec::new();
        if piped {
            lines.push(format!("{word}  {}  {meta}", s.fit(&name, usize::MAX)));
        } else {
            // The details sit at the right edge; on a narrow terminal only the number stays.
            let meta = if w < 64 { format!("#{}", j.id) } else { meta };
            let room = w.saturating_sub(5 + 2 + cells(&meta));
            name = s.fit(&name, room);
            lines.push(format!("  {mark} {}  {}", pad(&name, room), s.dim(&meta)));
        }

        let indent = if piped { "  " } else { "    " };
        let room = w.saturating_sub(indent.len() + 1);
        if word == "failed" {
            let c = if playlist { group.iter().find(|c| c.state == State::Failed).copied().unwrap_or(j) } else { j };
            let (words, _) = explain(c.error_code, c.error.as_deref().unwrap_or_default());
            let words = s.plain(&words);
            let wrapped = if piped { vec![words] } else { wrap(&words, room) };
            lines.extend(wrapped.into_iter().filter(|l| !l.is_empty()).map(|l| format!("{indent}{l}")));
        } else if word == "canceled" {
            lines.push(format!("{indent}{}", s.dim("canceled")));
        } else if let Some(f) = files.first() {
            let folder = std::path::Path::new(f).parent().map(|p| home(&p.to_string_lossy())).filter(|p| !p.is_empty()).unwrap_or_else(|| ".".into());
            let retry = if failed > 0 { hint("retry", j.id) } else { String::new() };
            // In a terminal a long folder loses its front; a pipe gets it whole.
            let folder = if piped { folder } else { s.fit_end(&folder, room) };
            if retry.is_empty() {
                lines.push(format!("{indent}{}", s.dim(&folder)));
            } else if piped || cells(&folder) + 4 + cells(&retry) <= room {
                lines.push(format!("{indent}{}    {retry}", s.dim(&folder)));
            } else {
                lines.push(format!("{indent}{}", s.dim(&folder)));
                lines.push(format!("{indent}{retry}"));
            }
        }
        lines
    }

    /// Redraw `lines` in place (for `queue --watch`).
    pub fn redraw(&self, lines: Vec<String>) {
        self.draw(&mut self.live.lock().unwrap(), lines);
    }
}

impl Style {
    /// A line that already has colour codes: left alone when it fits, else stripped and cut.
    fn fit_painted(&self, line: String, width: usize) -> String {
        if visible(&line) <= width {
            return line;
        }
        let mut plain = String::new();
        let mut chars = line.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                chars.by_ref().find(char::is_ascii_alphabetic);
            } else {
                plain.push(c);
            }
        }
        self.fit(&plain, width)
    }
}

/// What the options mean, in the words the parser accepts.
pub fn describe(o: &Options) -> Vec<String> {
    let mut v = vec![if o.mode == Mode::Audio { "audio".to_string() } else { "video".to_string() }];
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Color;

    fn ui() -> Ui {
        let err = Style { color: Color::None, utf8: true };
        Ui { tty: true, err, json: false, serve_log: AtomicBool::new(false), folder: "~/Videos".into(), live: Mutex::new(Live { solo: true, ..Live::default() }) }
    }

    fn job(id: u64, state: &str, title: &str) -> Job {
        serde_json::from_value(serde_json::json!({
            "id": id, "kind": "download", "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "options": {}, "state": state,
            "title": title, "site": "youtube", "folder": null, "index": null, "parent": null, "created": 0, "updated": 0,
            "progress": 0.37, "bytes": 81_000_000, "error": "boom", "attempts": 0, "formats": [], "output": null, "results": []
        }))
        .unwrap()
    }

    const LONG: &str = "一二三四五六七八九十 👨\u{200d}👩\u{200d}👧 cafe\u{301} a very long title that keeps going and going";
    const WIDTHS: [usize; 7] = [20, 29, 30, 47, 63, 80, 120];

    fn fits(lines: &[String], w: usize) {
        for l in lines {
            assert!(visible(l) < w.max(2), "{w}: {l:?}");
        }
    }

    #[test]
    fn every_screen_fits_the_terminal() {
        let u = ui();
        let s = u.err;
        let mut list = vec![job(1, "running", LONG), job(2, "running", LONG), job(3, "queued", LONG), job(4, "paused", LONG), job(5, "failed", LONG)];
        let mut p = job(6, "done", &format!("{LONG} (2 items)"));
        p.kind = Kind::Playlist;
        (p.state, p.items) = (State::Running, Some(Items { total: 2, saved: 1, failed: 0 }));
        list.push(p.clone());
        for (id, state) in [(7, "done"), (8, "running")] {
            let mut c = job(id, state, LONG);
            (c.parent, c.index) = (Some(6), Some((id - 6) as u32));
            list.push(c);
        }
        list[1].live = true;
        for w in WIDTHS {
            fits(&u.frame(&mut u.live.lock().unwrap(), &list, w), w);
            fits(&u.queue(&s, w, &list), w);
            let one = [job(1, "running", LONG)];
            let mut live = Live { solo: true, ..Live::default() };
            fits(&u.frame(&mut live, &one, w), w);
            let group: Vec<Job> = list[5..].to_vec();
            let mut live = Live { solo: true, ..Live::default() };
            fits(&u.frame(&mut live, &group, w), w);
        }
        // Finished entries: paths are never cut, so none here.
        let done = [job(1, "failed", LONG), job(2, "canceled", LONG)];
        for w in WIDTHS {
            fits(&u.history(&s, w, &done, 20), w);
        }
    }

    #[test]
    fn one_alone_and_several() {
        let u = ui();
        let one = [job(1, "running", "Never Gonna Give You Up")];
        let v = u.frame(&mut u.live.lock().unwrap(), &one, 80);
        assert_eq!(v[1], "  youtube.com, best quality, to ~/Videos");
        assert!(v[3].ends_with("37%") && visible(&v[3]) == 2 + 40 + 5, "{}", v[3]);
        assert!(v[4].contains("77 MB of 209 MB"), "{}", v[4]);
        let two = [job(1, "running", "a"), job(2, "queued", "b")];
        let v = u.frame(&mut u.live.lock().unwrap(), &two, 80);
        assert!(v[0].contains(" 37%   a"), "{}", v[0]);
        assert_eq!(v[1], "  1 running, 1 waiting");
    }

    #[test]
    fn listings_and_words() {
        let u = ui();
        let s = u.err;
        assert_eq!(u.queue(&s, 0, &[job(9, "failed", "Keep Singing")]), ["#9  failed  Keep Singing  stash retry 9"]);
        let mut p = job(7, "done", "Road trip");
        (p.kind, p.items) = (Kind::Playlist, Some(Items { total: 40, saved: 38, failed: 2 }));
        assert_eq!(u.queue(&s, 0, &[p.clone()]), ["#7  38/40  Road trip  playlist, 2 failed"]);
        p.items = Some(Items { total: 40, saved: 40, failed: 0 });
        assert_eq!(u.queue(&s, 0, &[p]), ["  Nothing in the queue."]);
        assert_eq!(u.queue(&s, 80, &[]), ["  Nothing in the queue."]);
        assert_eq!((size(9 * 1024 * 1024), size(212 << 20), size(1500 << 20)), ("9 MB".into(), "212 MB".into(), "1.5 GB".into()));
        assert_eq!((ago(5), ago(720), ago(7200), ago(90000)), ("just now".into(), "12 min ago".into(), "2 h ago".into(), "yesterday".into()));
        assert_eq!(explain(Some(ErrorCode::Removed), "x").1, "remove");
        assert_eq!(explain(Some(ErrorCode::Internal), "x").0, "Something went wrong in stash.");
        assert_eq!(hint(explain(None, "x").1, 3), "stash retry 3");
        assert_eq!(bare("https://www.youtube.com/watch?v=1"), "youtube.com/watch?v=1");
    }
}
