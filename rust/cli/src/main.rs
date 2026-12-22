//! Command-line front end over the shared engine, for desktop use, scripting and host testing.
//!
//!   stash [get] <text with links and words like "720p" or "as music">   queue the links and run the queue
//!   stash - [words]           the same, links from standard input, one per line
//!   stash                        in a terminal: paste links one after the other
//!   stash paste [words]       the links on the clipboard (or piped in)
//!   stash run                 run what is queued
//!   stash queue [--watch]     what is waiting and running
//!   stash history [--limit N] | history clear
//!   stash pause|resume|retry|cancel|remove <id…|all>
//!   stash prefs [words|reset] remembered options
//!   stash serve [--listen IP[:PORT]] [--pair] [--plain-http]   accept links from a phone (docs/IOS-SHORTCUT.md)
//!   stash sites | --sites     per-site status
//!   stash probe <url> | --probe <url>   extractor output as JSON
//!
//! Flags anywhere: --out DIR, --data DIR, --jobs N (downloads at once, default 3), --batch-file FILE / -a FILE
//! (links one per line, "-" = stdin), --no-ffmpeg, --json (stdout becomes JSON lines or one JSON document).
//! A subcommand is only recognised as the first word; any other first word is text, as before.
//! stdout carries saved file paths (or JSON); everything else goes to stderr. Exit codes: 0 done, 1 a job
//! failed or a link was skipped, 2 bad input, 75 the data folder is in use by another stash process that did not answer,
//! 130 interrupted, 141 stdout was closed early (a listing piped into `head`).
//!
//! pause|resume|retry|cancel|remove work while another process owns the data folder (`stash serve`
//! or a running download): the request goes to that process, which answers (see `inbox`).
//!
//! Live streams record until they end; Ctrl-C stops the recording and keeps it (a second Ctrl-C quits at once).

mod help;
mod inbox;
mod serve;
mod style;
mod ui;

use stash_engine::jobs::Store;
use stash_engine::{Caps, Engine, Job, Kind, Options, State, extract, finalize, http::Http};
use serde_json::{Value, json};
use std::fs::{File, TryLockError};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use style::{Style, size_of};
use ui::{Level, Ui};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

/// `println!` that ends the program quietly when stdout's reader has gone (`stash history | head`),
/// exiting 141 as a process killed by SIGPIPE would.
macro_rules! say {
    ($($t:tt)*) => {{
        use std::io::Write;
        let mut o = std::io::stdout().lock();
        if let Err(e) = writeln!(o, $($t)*).and_then(|_| o.flush()) {
            if e.kind() == std::io::ErrorKind::BrokenPipe {
                std::process::exit(141);
            }
        }
    }};
}

#[cfg(unix)]
extern "C" fn on_interrupt(_: libc::c_int) {
    if INTERRUPTED.swap(true, Ordering::Relaxed) {
        unsafe { libc::_exit(130) }
    }
}

fn catch_interrupt() {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGINT, on_interrupt as *const () as libc::sighandler_t);
    }
}

pub(crate) const SUBCOMMANDS: [&str; 16] =
    ["get", "paste", "run", "queue", "history", "pause", "resume", "retry", "cancel", "remove", "now", "prefs", "serve", "sites", "probe", "help"];

pub struct Ctx {
    pub out: PathBuf,
    /// `--out` was given to a command that only runs queued downloads: it wins over where they were first meant to go.
    pub move_all: bool,
    pub data: PathBuf,
    pub jobs: usize,
    pub ffmpeg: Option<PathBuf>,
    pub ui: Ui,
    /// `--from`, `--to`, `--stop-after` and `--stop-at`: start, end, seconds to record, Unix time.
    pub timing: (Option<f64>, Option<f64>, Option<u64>, Option<u64>),
}

/// Seconds from 90, 1:30 or 1:02:03; the last number may have a fraction.
fn seconds(s: &str) -> Option<f64> {
    let parts: Vec<&str> = s.split(':').collect();
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let (last, rest) = parts.split_last()?;
    let (whole, fraction) = last.split_once('.').unwrap_or((last, "0"));
    if parts.len() > 3 || !rest.iter().all(|p| digits(p)) || !digits(whole) || !digits(fraction) {
        return None;
    }
    let mut total = 0.0;
    for (i, p) in parts.iter().enumerate() {
        let n: f64 = p.parse().ok()?;
        if i > 0 && n >= 60.0 {
            return None;
        }
        total = total * 60.0 + n;
    }
    Some(total)
}

fn die(code: i32, msg: impl std::fmt::Display) -> ! {
    eprintln!("error: {}", Style::stderr().plain(&msg.to_string()));
    std::process::exit(code)
}

fn data_dir_from(data_flag: Option<String>, xdg: Option<String>, home: Option<String>) -> (PathBuf, Option<PathBuf>) {
    if let Some(d) = data_flag {
        return (PathBuf::from(d), None);
    }
    let base = xdg
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(home.unwrap_or_default()).join(".local").join("share"));
    (base.join("stash-cli"), Some(base.join("download")))
}

fn migrate_data_dir(new_dir: &Path, old_dir: &Path) {
    if !new_dir.exists() && old_dir.exists() {
        if let Some(parent) = new_dir.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(e) = std::fs::rename(old_dir, new_dir) {
            eprintln!("warning: could not move {} to {}: {e}", old_dir.display(), new_dir.display());
        }
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut take = |flag: &str| -> Option<String> {
        let i = args.iter().position(|a| a == flag)?;
        args.remove(i);
        (i < args.len()).then(|| args.remove(i))
    };
    let out_flag = take("--out");
    let (data, old_data) = data_dir_from(take("--data"), std::env::var("XDG_DATA_HOME").ok(), std::env::var("HOME").ok());
    let probe = take("--probe");
    let jobs: usize = take("--jobs").map_or(3, |n| n.parse().unwrap_or_else(|_| die(2, "--jobs needs a number")));
    let limit: usize = take("--limit").map_or(20, |n| n.parse().unwrap_or_else(|_| die(2, "--limit needs a number")));
    let mut time = |flag: &str| take(flag).map(|t| seconds(&t).unwrap_or_else(|| die(2, format!("{flag} needs a time such as 90, 1:30 or 1:02:03"))));
    let (from, to) = (time("--from"), time("--to"));
    let stop_after = time("--stop-after").map(|s| s.ceil() as u64);
    let stop_at = take("--stop-at").map(|t| t.parse().unwrap_or_else(|_| die(2, "--stop-at needs a Unix time in seconds, as `date -d 21:30 +%s` prints")));
    let timing = (from, to, stop_after, stop_at);
    let listen = take("--listen");
    let web = take("--web").map(PathBuf::from);
    let mut batch = take("--batch-file").or_else(|| take("-a")).map(|f| {
        let r = if f == "-" { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(&f) };
        r.unwrap_or_else(|e| die(2, format!("cannot read {f}: {e}")))
    });
    let mut flag = |name: &str| args.iter().position(|a| a == name).map(|i| args.remove(i)).is_some();
    let no_ffmpeg = flag("--no-ffmpeg");
    let json = flag("--json");
    let watch = flag("--watch");
    let pair = flag("--pair");
    let plain_http = flag("--plain-http");
    if flag("--help") || flag("-h") {
        // `stash serve --help` is the serve page; `stash --help` the overview.
        let topic = args.first().filter(|a| SUBCOMMANDS.contains(&a.as_str())).map(String::as_str);
        return help::print(topic.filter(|t| help::page(Some(t)).is_some()));
    }
    if args.first().map(String::as_str) == Some("--sites") {
        return sites(json);
    }
    if let Some(u) = probe {
        if let Some(old) = &old_data {
            migrate_data_dir(&data, old);
        }
        return probe_url(&data, &u);
    }
    // An option left over here is one we do not know. Ignoring it would save to the wrong folder without a word.
    if let Some(a) = args.iter().find(|a| a.len() > 1 && a.starts_with('-')) {
        die(2, format!("unknown option {a}; see `stash --help`"));
    }
    if let Some(old) = &old_data {
        migrate_data_dir(&data, old);
    }
    let sub = args.first().filter(|a| SUBCOMMANDS.contains(&a.as_str())).cloned();
    if sub.is_some() {
        args.remove(0);
    }
    if timing != (None, None, None, None) && !matches!(sub.as_deref(), None | Some("get" | "paste")) {
        die(2, "--from, --to, --stop-after and --stop-at go with a link to save");
    }
    // `stash -`: links from standard input.
    if matches!(sub.as_deref(), None | Some("get")) && args.iter().any(|a| a == "-") {
        args.retain(|a| a != "-");
        let text = std::io::read_to_string(std::io::stdin()).unwrap_or_else(|e| die(2, format!("cannot read standard input: {e}")));
        batch = Some(batch.map_or(String::new(), |b| b + "\n") + &text);
    }
    let ffmpeg = if no_ffmpeg { None } else { finalize::find_ffmpeg() };
    let move_all = out_flag.is_some() && matches!(sub.as_deref(), Some("run" | "resume" | "retry" | "now"));
    let out = PathBuf::from(out_flag.unwrap_or_else(|| ".".into()));
    let ui = Ui::new(json, &out);
    let ctx = Ctx { out, move_all, data, jobs, ffmpeg, ui, timing };
    let one_arg = |args: &[String], what: &str| -> String {
        match args {
            [a] => a.clone(),
            _ => die(2, format!("{} takes {what}", sub.as_deref().unwrap_or_default())),
        }
    };
    match sub.as_deref() {
        Some("help") => match args.as_slice() {
            [] => help::print(None),
            [t] if help::page(Some(t)).is_some() => help::print(Some(t)),
            [t] => die(2, format!("no help page for \"{t}\"; try `stash help`")),
            _ => die(2, "help takes one topic, like `stash help serve`"),
        },
        Some("sites") => sites(json),
        Some("probe") => probe_url(&ctx.data, &one_arg(&args, "one link")),
        Some("queue") if args.is_empty() => queue(&ctx, watch),
        Some("queue") => die(2, "queue takes no links; to save links, use `stash get …`"),
        Some("history") => match args.as_slice() {
            [] => history(&ctx, limit),
            [c] if c == "clear" => clear_history(&ctx),
            _ => die(2, "history takes `clear` or nothing"),
        },
        Some(action @ ("pause" | "resume" | "retry" | "cancel" | "remove" | "now")) => control(&ctx, action, &args),
        Some("prefs") => prefs(&ctx, &args),
        Some("serve") => serve::run(&ctx, listen.as_deref(), pair, plain_http, web.as_deref()),
        Some("paste") => {
            let text = clipboard().unwrap_or_else(|e| die(2, e));
            let links = stash_engine::links::extract_links(&text);
            if links.is_empty() {
                die(2, "No link found on the clipboard");
            }
            // Only the links: words in copied text are not commands. Words on the command line still are.
            get(&ctx, links.into_iter().chain(args).collect::<Vec<_>>().join(" "))
        }
        Some("run") if !args.is_empty() => die(2, "run takes no links; to save links, use `stash get …`"),
        None if args.is_empty() && batch.is_none() => no_words(&ctx),
        _ => {
            // Batch-file lines are links; '#' starts a comment, as in yt-dlp's --batch-file.
            let lines = batch.iter().flat_map(|b| b.lines()).map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
            get(&ctx, lines.chain(args.iter().map(String::as_str)).collect::<Vec<_>>().join(" "))
        }
    }
}

fn sites(json: bool) {
    if json {
        let v: Vec<Value> = extract::SITES.iter().map(|(s, d)| json!({ "site": s, "notes": d })).collect();
        return say!("{}", Value::Array(v));
    }
    let st = Style::stdout();
    let tty = std::io::stdout().is_terminal();
    let room = size_of(1).0.min(76);
    for (s, d) in extract::SITES {
        if !tty {
            say!("{}: {}", st.plain(s), st.plain(d));
            continue;
        }
        for l in style::wrap(&st.plain(s), room.saturating_sub(2)) {
            say!("  {l}");
        }
        for l in style::wrap(&st.plain(d), room.saturating_sub(6)) {
            say!("      {}", st.dim(&l));
        }
    }
}

fn probe_url(data: &Path, url: &str) {
    stash_engine::persist::init(data);
    match extract::extract(&Http::new(), url, &Options::default()) {
        Ok(x) => say!("{}", serde_json::to_string_pretty(&x).unwrap()),
        Err(e) => die(1, e),
    }
}

/// Only one process may own a data folder: the job store, its log and running downloads' cancel flags
/// live in that process. Read-only views load the store without the lock; queue controls from a second
/// process go through the owner (see `inbox`). `Ok(None)`: another process holds it.
fn try_lock(data: &Path) -> Result<Option<File>, String> {
    std::fs::create_dir_all(data).map_err(|e| format!("cannot create {}: {e}", data.display()))?;
    let f = File::options().create(true).truncate(false).write(true).open(data.join("lock")).map_err(|e| format!("cannot open {}: {e}", data.join("lock").display()))?;
    match f.try_lock() {
        Ok(()) => Ok(Some(f)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(format!("cannot lock {}: {e}", data.display())),
    }
}

fn busy(data: &Path) -> ! {
    eprintln!(
        "error: {} is in use by another stash process (`stash serve`, or a download still running). Stop it first, or use --data DIR.",
        data.display()
    );
    std::process::exit(75)
}

/// The folder's lock, waiting a moment first: read-only views and quick commands hold it only briefly.
fn lock(data: &Path) -> File {
    let deadline = std::time::Instant::now() + Duration::from_secs(1);
    loop {
        match try_lock(data).unwrap_or_else(|e| die(1, e)) {
            Some(f) => return f,
            None if std::time::Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            None => busy(data),
        }
    }
}

fn engine_for(ctx: &Ctx, guard: File) -> (File, Engine) {
    let caps = Caps { ffmpeg: ctx.ffmpeg.is_some(), ..Caps::default() };
    let engine = Engine::open(&ctx.data, caps).unwrap_or_else(|e| die(1, e));
    // Requests a previous owner claimed and never answered are dead.
    inbox::sweep(&ctx.data, true);
    (guard, engine)
}

fn open(ctx: &Ctx) -> (File, Engine) {
    engine_for(ctx, lock(&ctx.data))
}

/// Pause, resume, retry, cancel or remove jobs in this process's engine. `all` means every top-level
/// job the action applies to; jobs it does not apply to are skipped silently.
pub fn apply_control(engine: &Engine, action: &str, ids: &[u64], all: bool) -> Vec<inbox::Outcome> {
    let targets: Vec<u64> = if all {
        engine.jobs().iter().filter(|j| j.parent.is_none() && j.kind != Kind::Import).map(|j| j.id).collect()
    } else {
        ids.to_vec()
    };
    targets
        .into_iter()
        .filter_map(|id| match engine.control(id, action) {
            Ok(()) => Some(inbox::Outcome { id, error: None }),
            Err(_) if all => None,
            Err(e) => Some(inbox::Outcome { id, error: Some(e) }),
        })
        .collect()
}

/// The owner's side of `inbox`: answer requests from other processes and say what they did.
pub fn answer_requests(ctx: &Ctx, engine: &Engine, owner: &str) {
    inbox::serve(&ctx.data, owner, |r| {
        let out = apply_control(engine, &r.action, &r.ids, r.all);
        for o in &out {
            match &o.error {
                None => ctx.ui.note(Level::Info, &format!("{} #{} (asked by another process)", r.action, o.id)),
                Some(e) => ctx.ui.note(Level::Warn, &format!("#{}: {e} (asked by another process)", o.id)),
            }
        }
        out
    });
}

/// The job store for a read-only view, written by whichever process owns the folder. Nothing is
/// written here. A job left `running` by a process that is gone is shown as queued, as the next owner
/// will see it.
fn load(ctx: &Ctx) -> Store {
    let mut st = Store::read(&ctx.data).unwrap_or_else(|e| die(1, e));
    let owned = !st.jobs.iter().any(|j| j.state == State::Running) || matches!(try_lock(&ctx.data), Ok(None));
    if !owned {
        st.jobs.iter_mut().filter(|j| j.state == State::Running).for_each(|j| j.state = State::Queued);
    }
    st
}

/// A job as scripts and the phone see it. `paths: false` gives file names only, for the network.
pub fn view(j: &Job, paths: bool) -> Value {
    let files: Vec<String> = j
        .results
        .iter()
        .map(|r| if paths { r.clone() } else { Path::new(r).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() })
        .collect();
    let mut v = json!({
        "id": j.id, "kind": j.kind, "state": j.state, "url": j.url, "title": j.title, "site": j.site,
        "progress": j.progress, "bytes": j.bytes, "live": j.live, "files": files,
        "error": if paths { j.error.clone() } else { j.error.as_deref().map(without_paths) },
        "error_code": j.error_code, "attempts": j.attempts, "stage": j.stage, "thumbnail": j.thumbnail,
        "missing_subtitles": j.missing_subtitles,
        "options": j.options, "parent": j.parent, "index": j.index, "created": j.created, "updated": j.updated,
    });
    if let Some(items) = j.items {
        v["items"] = json!(items);
    }
    v
}

/// An error message with every absolute local path cut down to its file name, for `stash serve`'s
/// responses: tool output (ffprobe, ffmpeg) quotes the work folder, which must not leave this machine.
pub fn without_paths(e: &str) -> String {
    let mut out = String::with_capacity(e.len());
    let mut rest = e;
    while let Some(c) = rest.chars().next() {
        let starts_word = out.is_empty() || out.ends_with(|p: char| p.is_whitespace() || "('\"[=,".contains(p));
        let path_start = c == '/' || c == '~' || (c.is_ascii_alphabetic() && rest[1..].starts_with(":\\"));
        if starts_word && path_start {
            let end = rest.find(|p: char| p.is_whitespace() || "'\")],;".contains(p)).unwrap_or(rest.len());
            let word = &rest[..end];
            let (body, tail) = match word.strip_suffix(':') { Some(b) => (b, ":"), None => (word, "") };
            let name = body.rsplit(['/', '\\']).next().unwrap_or("");
            if body.contains(['/', '\\']) && !name.is_empty() {
                out.push_str(name);
                out.push_str(tail);
                rest = &rest[end..];
                continue;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// Finalises finished downloads and reports every job a worker hands back.
pub struct Runner<'a> {
    pub engine: &'a Engine,
    pub ctx: &'a Ctx,
    pub failed: AtomicBool,
}

impl Runner<'_> {
    fn event(&self, event: &str, id: u64) {
        let all = self.engine.jobs();
        if let Some(j) = all.iter().find(|j| j.id == id) {
            self.ctx.ui.out(&json!({ "event": event, "job": view(j, true) }).to_string());
        }
    }

    /// Where `j` was meant to go when it was queued, else `--out`.
    fn save_dir(&self, j: &Job) -> PathBuf {
        let out = &self.ctx.out;
        let own = j.save_to.clone().or_else(|| self.engine.jobs().into_iter().find(|p| Some(p.id) == j.parent)?.save_to);
        match own {
            // The same folder stays as it was typed, for the printed path.
            Some(dir) if !self.ctx.move_all && std::path::absolute(out).ok().as_ref() != Some(&dir) => dir,
            _ => out.clone(),
        }
    }

    pub fn finish(&self, id: u64) {
        let ui = &self.ctx.ui;
        let Some(j) = self.engine.jobs().into_iter().find(|j| j.id == id) else { return };
        match j.state {
            // A playlist is a group: its items report themselves, then it closes.
            _ if j.kind == Kind::Playlist => {
                if !ui.tty {
                    ui.note(Level::Info, &format!("#{id} playlist: {}, {} items", j.title.as_deref().unwrap_or_default(), j.items.map_or(0, |i| i.total)));
                }
                if ui.json {
                    self.event("state", id);
                }
                ui.playlist_over(id, &self.engine.jobs());
                return;
            }
            State::Downloaded => match self.engine.finalize_local(id, &self.save_dir(&j), self.ctx.ffmpeg.as_deref()) {
                Ok(result) => {
                    if !j.missing_subtitles.is_empty() {
                        ui.note(Level::Warn, &format!("#{id} warning: could not save subtitles for {}", j.missing_subtitles.join(", ")));
                    }
                    // A GIF left as an MP4 says so in its own row.
                    let kept = result.note.filter(|n| ui.tty && n.starts_with("saved as"));
                    if let Some(note) = result.note.filter(|_| kept.is_none()) {
                        ui.note(Level::Info, &format!("#{id}: {note}"));
                    }
                    ui.finished(&j, &result.files, kept);
                    if ui.json {
                        self.event("done", id);
                    } else if !ui.serve_log.load(Ordering::Relaxed) {
                        result.files.iter().for_each(|f| ui.out(f));
                    }
                }
                Err(e) => {
                    self.failed.store(true, Ordering::Relaxed);
                    let j = self.engine.jobs().into_iter().find(|j| j.id == id).unwrap_or_else(|| j.clone());
                    ui.failed(&j, &format!("finalise failed: {e}"));
                    if ui.json {
                        self.event("failed", id);
                    }
                }
            },
            State::Failed => {
                self.failed.store(true, Ordering::Relaxed);
                ui.failed(&j, j.error.as_deref().unwrap_or_default());
                if ui.json {
                    self.event("failed", id);
                }
            }
            // Running: another worker already picked up the retry.
            State::Queued | State::Running => {
                let line = match j.error.as_deref().filter(|e| !e.is_empty()) {
                    _ if INTERRUPTED.load(Ordering::Relaxed) => format!("#{id} stopped; it continues next time"),
                    _ if j.error_code == Some(stash_engine::ErrorCode::BotCheck) => format!("#{id} YouTube wants a sign-in check. Trying again in a few minutes"),
                    Some(e) => format!("#{id} will retry: {e}"),
                    None => format!("#{id} will retry"),
                };
                ui.note(Level::Info, &line);
                if ui.json {
                    self.event("retry", id);
                }
            }
            s => {
                ui.note(Level::Info, &format!("#{id} {}: {}", format!("{s:?}").to_lowercase(), j.title.as_deref().unwrap_or_default()));
                if ui.json {
                    self.event("state", id);
                }
            }
        }
        if let Some(p) = j.parent {
            ui.playlist_over(p, &self.engine.jobs());
        }
    }
}

/// Queue every link in `text` and name the ones left out. `Ok(true)` when some were.
fn submit(ctx: &Ctx, engine: &Engine, text: &str) -> Result<bool, String> {
    let (start, end, stop_after, stop_at) = ctx.timing;
    let options = engine.preview(text, &engine.prefs().timed(start, end, stop_after, stop_at))?.options;
    let done = engine.stash(text, &options, None)?;
    if let Ok(dir) = std::path::absolute(&ctx.out) {
        engine.save_to(&done.jobs, &dir);
    }
    done.skipped.iter().for_each(|s| ctx.ui.skipped(&s.url, "not supported"));
    for j in &done.jobs {
        if ctx.ui.json {
            ctx.ui.out(&json!({ "event": "queued", "job": view(j, true) }).to_string());
        } else if !ctx.ui.tty {
            eprintln!("queued #{} {} {} {}", j.id, j.url, ctx.ui.err.glyph("·", "-"), ui::describe(&j.options).join(ctx.ui.err.glyph(" · ", ", ")));
        }
    }
    Ok(!done.skipped.is_empty())
}

/// Queue the links in `text`, then run the queue.
fn get(ctx: &Ctx, text: String) {
    let (_guard, engine) = open(ctx);
    let mut skipped = false;
    if !text.trim().is_empty() {
        skipped = submit(ctx, &engine, &text).unwrap_or_else(|e| die(2, e));
    }
    exit_after_run(ctx, &engine, skipped)
}

fn exit_after_run(ctx: &Ctx, engine: &Engine, skipped: bool) -> ! {
    let code = run(ctx, engine);
    std::process::exit(if code == 0 && skipped { 1 } else { code })
}

/// `stash` on its own: the prompt in a terminal, else the queue if it has work, else the help.
fn no_words(ctx: &Ctx) {
    if !ctx.ui.json && ctx.ui.tty && std::io::stdin().is_terminal() {
        return prompt(ctx);
    }
    let (_guard, engine) = open(ctx);
    if !ctx.ui.json && !engine.has_work() && engine.ready().is_empty() {
        return help::print(None);
    }
    exit_after_run(ctx, &engine, false)
}

/// "2 downloading, 1 needs you.", or nothing when there is nothing to say.
fn queue_line(jobs: &[Job]) -> Option<String> {
    let n = |s: State| jobs.iter().filter(|j| j.state == s && j.kind == Kind::Download).count();
    let parts: Vec<String> = [(n(State::Running), "downloading"), (n(State::Queued), "waiting"), (n(State::Failed), "needs you")]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, what)| format!("{n} {}", if n > 1 && what == "needs you" { "need you" } else { what }))
        .collect();
    (!parts.is_empty()).then(|| parts.join(", ") + ".")
}

/// Ask for links, download them, ask again. Whole lines, no raw mode; Ctrl-C and Ctrl-D leave.
fn prompt(ctx: &Ctx) {
    let (ui, st) = (&ctx.ui, ctx.ui.err);
    let width = size_of(2).0;
    let cut = |s: &str| format!("  {}", st.fit(s, width.saturating_sub(3)));
    let mut lines = if width >= 36 { st.logo(false) } else { Vec::new() };
    if let Some(q) = queue_line(&load(ctx).jobs) {
        lines.extend([cut(&q), String::new()]);
    }
    lines.extend(style::wrap("Paste a link. Enter on its own leaves.", width.saturating_sub(3)).iter().map(|l| format!("  {l}")));
    ui.say(&lines);
    let (send, typed) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let mut worst = 0;
    loop {
        eprint!("  {} ", st.accent(st.glyph("›", ">")));
        let Ok(mut text) = typed.recv() else {
            eprintln!();
            break;
        };
        // Several pasted links arrive as several lines: take them as one paste.
        while let Ok(more) = typed.recv_timeout(Duration::from_millis(50)) {
            text = text + " " + &more;
        }
        match text.trim() {
            "" => break,
            "?" => help::print(None),
            text => {
                let (_guard, engine) = open(ctx);
                match submit(ctx, &engine, text) {
                    Err(e) => ui.say(&[cut(&st.plain(&e))]),
                    Ok(skipped) => {
                        let code = run(ctx, &engine);
                        // The next Ctrl-C leaves again.
                        #[cfg(unix)]
                        unsafe {
                            libc::signal(libc::SIGINT, libc::SIG_DFL);
                        }
                        if code == 130 {
                            std::process::exit(130);
                        }
                        worst = worst.max(if skipped { 1 } else { code });
                    }
                }
            }
        }
    }
    std::process::exit(worst)
}

/// Finalise what a previous run left downloaded, then run the queue until it is empty.
/// Returns the exit code.
fn run(ctx: &Ctx, engine: &Engine) -> i32 {
    let runner = Runner { engine, ctx, failed: AtomicBool::new(false) };
    ctx.ui.begin();
    engine.ready().iter().for_each(|j| runner.finish(j.id));
    catch_interrupt();
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            let mut n = 0u32;
            while !done.load(Ordering::Relaxed) {
                if INTERRUPTED.load(Ordering::Relaxed) {
                    ctx.ui.note(Level::Info, "stopping: live recordings are kept, the rest resume next time (Ctrl-C quits)");
                    engine.stop_all();
                    return;
                }
                if n.is_multiple_of(2) {
                    answer_requests(ctx, engine, "run");
                    // Five frames a second.
                    ctx.ui.tick(|| engine.jobs());
                }
                n = n.wrapping_add(1);
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        engine.run_all(ctx.jobs, |id| runner.finish(id));
        done.store(true, Ordering::Relaxed);
    });
    ctx.ui.done();
    if INTERRUPTED.load(Ordering::Relaxed) { 130 } else if runner.failed.into_inner() { 1 } else { 0 }
}

/// Playlists are listed with their items, so a script can pause or resume the whole one.
fn waiting(st: &Store) -> Vec<&Job> {
    st.jobs.iter().filter(|j| !matches!(j.state, State::Done | State::Canceled) && j.kind != Kind::Import).collect()
}

fn queue(ctx: &Ctx, watch: bool) {
    let ui = &ctx.ui;
    if ui.json {
        let st = load(ctx);
        let v: Vec<Value> = waiting(&st).iter().map(|j| view(j, true)).collect();
        return say!("{}", json!({ "jobs": v }));
    }
    if !(watch && ui.tty) {
        let st = Style::stdout();
        let width = if std::io::stdout().is_terminal() { size_of(1).0 } else { 0 };
        return ui.queue(&st, width, &load(ctx).jobs).iter().for_each(|l| say!("{l}"));
    }
    loop {
        let jobs = load(ctx).jobs;
        ui.redraw(ui.queue(&ui.err, size_of(2).0, &jobs));
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn history(ctx: &Ctx, limit: usize) {
    let ui = &ctx.ui;
    let st = load(ctx);
    if ui.json {
        let mut done: Vec<&Job> = st.jobs.iter().filter(|j| matches!(j.state, State::Done | State::Failed | State::Canceled) && j.kind != Kind::Playlist).collect();
        done.sort_by_key(|j| std::cmp::Reverse((j.updated, j.id)));
        done.truncate(limit);
        let v: Vec<Value> = done.iter().map(|j| view(j, true)).collect();
        return say!("{}", json!({ "jobs": v }));
    }
    let width = if std::io::stdout().is_terminal() { size_of(1).0 } else { 0 };
    ui.history(&Style::stdout(), width, &st.jobs, limit).iter().for_each(|l| say!("{l}"));
}

fn clear_history(ctx: &Ctx) {
    let (_guard, engine) = open(ctx);
    let before = engine.jobs().len();
    engine.clear_finished();
    let n = before - engine.jobs().len();
    if ctx.ui.json {
        say!("{}", json!({ "cleared": n }));
    } else {
        eprintln!("{}", ctx.ui.err.dim(&format!("  Forgot {n} finished entries. Saved files are not touched.")));
    }
}

fn control(ctx: &Ctx, action: &str, args: &[String]) {
    if args.is_empty() {
        die(2, format!("{action} takes job numbers (see `stash queue`) or `all`"));
    }
    let all = args.iter().any(|a| a == "all");
    let ids: Vec<u64> = args
        .iter()
        .filter(|a| *a != "all")
        .map(|a| a.trim_start_matches('#').parse().ok().filter(|&n: &u64| n > 0).unwrap_or_else(|| die(2, format!("not a job number: {a}"))))
        .collect();
    if all && !ids.is_empty() {
        die(2, format!("{action} takes job numbers or `all`, not both"));
    }
    if ids.len() > inbox::MAX_IDS {
        die(2, format!("at most {} job numbers at once", inbox::MAX_IDS));
    }
    let guard = try_lock(&ctx.data).unwrap_or_else(|e| die(1, e));
    let (outcomes, engine, owner) = match guard {
        Some(g) => {
            let (g, engine) = engine_for(ctx, g);
            (apply_control(&engine, action, &ids, all), Some((g, engine)), None)
        }
        None => {
            // Another process owns the queue: ask it.
            let req = inbox::Request { v: 1, action: action.into(), ids: ids.clone(), all };
            match inbox::send(&ctx.data, &req, Duration::from_secs(5), || try_lock(&ctx.data).ok().flatten()) {
                Ok(inbox::Sent::Answered(r)) => {
                    if let Some(e) = r.error {
                        die(1, format!("the other stash process refused: {e}"));
                    }
                    (r.results, None, Some(r.owner))
                }
                Ok(inbox::Sent::Yours(g)) => {
                    let (g, engine) = engine_for(ctx, g);
                    (apply_control(&engine, action, &ids, all), Some((g, engine)), None)
                }
                Ok(inbox::Sent::NoAnswer) => busy(&ctx.data),
                Err(e) => die(1, e),
            }
        }
    };
    let mut failed = false;
    let mut changed = 0;
    for o in &outcomes {
        match &o.error {
            None => {
                changed += 1;
                if ctx.ui.json {
                    ctx.ui.out(&json!({ "event": action, "id": o.id }).to_string());
                } else {
                    ctx.ui.note(Level::Info, &format!("{action} #{}", o.id));
                }
            }
            Some(e) => {
                failed = true;
                ctx.ui.note(Level::Fail, &format!("#{}: {e}", o.id));
            }
        }
    }
    if all && changed == 0 && !ctx.ui.json {
        ctx.ui.note(Level::Info, &format!("Nothing to {action}."));
    }
    if let Some(owner) = &owner
        && changed > 0
        && !ctx.ui.json
    {
        let who = if owner == "serve" { "`stash serve`" } else { "the download already running" };
        let then = if matches!(action, "resume" | "retry" | "now") { " and runs it there" } else { "" };
        ctx.ui.note(Level::Info, &format!("done by {who}{then}"));
    }
    if failed {
        std::process::exit(1);
    }
    // A resumed or retried job runs now, as `stash run` would.
    if let Some((_guard, engine)) = engine
        && matches!(action, "resume" | "retry" | "now")
        && changed > 0
    {
        std::process::exit(run(ctx, &engine));
    }
}

fn prefs(ctx: &Ctx, args: &[String]) {
    let ui = &ctx.ui;
    let show = |o: &Options| {
        if ui.json {
            return say!("{}", serde_json::to_string(o).unwrap());
        }
        let playlist = match o.playlist {
            Some(true) => "whole playlist",
            Some(false) => "single item",
            None => "follow the link",
        };
        let rows = [
            ("mode", if o.mode == stash_engine::Mode::Audio { "audio only".to_string() } else { "video".to_string() }),
            ("height", o.max_height.map_or("best".into(), |h| format!("up to {h}p"))),
            ("format", if o.compat { "compatible (H.264 + AAC)".into() } else { "original".into() }),
            ("subtitles", if o.subtitles { "saved when the site has them".into() } else { "off".into() }),
            ("playlists", playlist.into()),
        ];
        for (k, v) in rows {
            let st = Style::stdout();
            say!("  {}{v}", st.dim(&format!("{k:<11}")));
        }
    };
    if args.is_empty() {
        return show(&load(ctx).prefs);
    }
    let (_guard, engine) = open(ctx);
    let words = args.join(" ");
    let next = if words == "reset" {
        Options::default()
    } else {
        let cmd = engine.preview(&words, &engine.prefs()).unwrap_or_else(|e| die(2, e));
        if !cmd.urls.is_empty() {
            die(2, "prefs takes words, not links");
        }
        if cmd.understood.is_empty() && cmd.options == engine.prefs() {
            die(2, format!("nothing understood in \"{words}\"; try words like: audio, video, 720p, best, compatible, no subtitles, whole playlist, single item, reset"));
        }
        if !ui.json && !cmd.understood.is_empty() {
            eprintln!("{}", ui.err.dim(&format!("  understood: {}", cmd.understood.join(", "))));
        }
        cmd.options
    };
    engine.set_prefs(next.clone()).unwrap_or_else(|e| die(2, e));
    show(&next);
}

/// Text from the clipboard, or from stdin when it is piped in.
fn clipboard() -> Result<String, String> {
    if !std::io::stdin().is_terminal() {
        return std::io::read_to_string(std::io::stdin()).map_err(|e| format!("cannot read stdin: {e}"));
    }
    let tools: [(&str, &[&str]); 5] = [
        ("wl-paste", &["--no-newline"]),
        ("xclip", &["-selection", "clipboard", "-o"]),
        ("xsel", &["--clipboard", "--output"]),
        ("pbpaste", &[]),
        ("powershell", &["-NoProfile", "-Command", "Get-Clipboard"]),
    ];
    for (cmd, args) in tools {
        if let Ok(o) = std::process::Command::new(cmd).args(args).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output()
            && o.status.success()
        {
            return Ok(String::from_utf8_lossy(&o.stdout).into_owned());
        }
    }
    Err("no clipboard tool found (install wl-clipboard or xclip), or pipe the text in: … | stash paste".into())
}

#[cfg(test)]
mod paths_tests {
    use super::without_paths;

    #[test]
    fn times_are_read_as_seconds_or_clocks() {
        for (s, want) in [("90", 90.0), ("1:30", 90.0), ("1:02:03", 3723.0), ("0:01.5", 1.5), ("90:00", 5400.0)] {
            assert_eq!(super::seconds(s), Some(want), "{s}");
        }
        for s in ["", "1:", ":30", "1:60", "-5", "1:2:3:4", "1e3", "nan", "5s", "1.5:00", "+1"] {
            assert_eq!(super::seconds(s), None, "{s}");
        }
    }

    #[test]
    fn local_paths_become_file_names() {
        assert_eq!(
            without_paths("ffprobe could not read the file (moov atom not found\n/tmp/x/d/work/2/media.mp4: Invalid data)"),
            "ffprobe could not read the file (moov atom not found\nmedia.mp4: Invalid data)"
        );
        assert_eq!(without_paths("cannot write '/home/me/Videos/a b.mkv'"), "cannot write 'a b.mkv'");
        assert_eq!(without_paths("open C:\\Users\\me\\x.mp4 failed"), "open x.mp4 failed");
        assert_eq!(without_paths("HTTP 404 for https://example.com/a/b.mp4"), "HTTP 404 for https://example.com/a/b.mp4");
        assert_eq!(without_paths("1/2 parts and / alone"), "1/2 parts and / alone");
    }

    #[test]
    fn data_dir_uses_stash_cli_and_migrates_old_folder() {
        use std::path::PathBuf;
        // Default uses ~/.local/share/stash-cli (not stash, which belongs to desktop).
        let (new_d, old_d) = super::data_dir_from(None, None, Some("/home/u".into()));
        assert_eq!(new_d, PathBuf::from("/home/u/.local/share/stash-cli"));
        assert_eq!(old_d, Some(PathBuf::from("/home/u/.local/share/download")));

        // XDG_DATA_HOME overrides the base folder.
        let (new_d, old_d) = super::data_dir_from(None, Some("/xdg".into()), Some("/home/u".into()));
        assert_eq!(new_d, PathBuf::from("/xdg/stash-cli"));
        assert_eq!(old_d, Some(PathBuf::from("/xdg/download")));

        // --data wins and skips migration.
        let (new_d, old_d) = super::data_dir_from(Some("/custom".into()), Some("/xdg".into()), Some("/home/u".into()));
        assert_eq!(new_d, PathBuf::from("/custom"));
        assert_eq!(old_d, None);

        // Renames old -> new when new does not exist.
        let root = std::env::temp_dir().join(format!("stash-cli-migrate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let old = root.join("download");
        let new = root.join("stash-cli");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("marker"), b"ok").unwrap();
        super::migrate_data_dir(&new, &old);
        assert!(!old.exists());
        assert_eq!(std::fs::read(new.join("marker")).unwrap(), b"ok");

        // Does not touch existing new dir even if old exists again.
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("marker"), b"old").unwrap();
        super::migrate_data_dir(&new, &old);
        assert!(old.exists());
        assert_eq!(std::fs::read(new.join("marker")).unwrap(), b"ok");
        let _ = std::fs::remove_dir_all(&root);
    }
}
