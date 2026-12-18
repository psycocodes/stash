//! Command-line front end over the shared engine, for desktop use, scripting and host testing.
//!
//!   download [get] <text with links and words like "720p" or "as music">   queue the links and run the queue
//!   download paste [words]       the links on the clipboard (or piped in)
//!   download run                 run what is queued
//!   download queue [--watch]     what is waiting and running
//!   download history [--limit N] | history clear
//!   download pause|resume|retry|cancel|remove <id…|all>
//!   download prefs [words|reset] remembered options
//!   download serve [--listen IP[:PORT]] [--pair]   accept links from a phone (docs/IOS-SHORTCUT.md)
//!   download sites | --sites     per-site status
//!   download probe <url> | --probe <url>   extractor output as JSON
//!
//! Flags anywhere: --out DIR, --data DIR, --jobs N (downloads at once, default 3), --batch-file FILE / -a FILE
//! (links one per line, "-" = stdin), --no-ffmpeg, --json (stdout becomes JSON lines or one JSON document).
//! A subcommand is only recognised as the first word; any other first word is text, as before.
//! stdout carries saved file paths (or JSON); everything else goes to stderr. Exit codes: 0 done, 1 a job
//! failed, 2 bad input, 75 the data folder is in use by another download process, 130 interrupted.
//!
//! Live streams record until they end; Ctrl-C stops the recording and keeps it (a second Ctrl-C quits at once).

mod serve;
mod ui;

use download_engine::jobs::Store;
use download_engine::{Caps, Engine, Job, Kind, Options, State, extract, finalize, http::Http};
use serde_json::{Value, json};
use std::fs::{File, TryLockError};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use ui::{Level, Ui};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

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

const SUBCOMMANDS: [&str; 15] =
    ["get", "paste", "run", "queue", "history", "pause", "resume", "retry", "cancel", "remove", "prefs", "serve", "sites", "probe", "help"];

const USAGE: &str = "download: save media from links (Stash, command line)

  download <link or text>        save the links; words like 720p, \"as music\", \"no subtitles\" set options
  download paste [words]         save the links on the clipboard (or piped in)
  download run                   run what is queued
  download queue [--watch]       what is waiting and running
  download history [--limit N]   saved, failed and canceled (history clear: forget them)
  download pause|resume|retry|cancel|remove <id…|all>
  download prefs [words|reset]   remembered options
  download serve [--listen IP[:PORT]] [--pair]   take links from a phone (docs/IOS-SHORTCUT.md)
  download sites                 what each site supports
  download probe <url>           extractor output as JSON

  --out DIR  --data DIR  --jobs N  --batch-file FILE (-a)  --no-ffmpeg  --json";

pub struct Ctx {
    pub out: PathBuf,
    pub data: PathBuf,
    pub jobs: usize,
    pub ffmpeg: Option<PathBuf>,
    pub ui: Ui,
}

fn die(code: i32, msg: impl std::fmt::Display) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(code)
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut take = |flag: &str| -> Option<String> {
        let i = args.iter().position(|a| a == flag)?;
        args.remove(i);
        (i < args.len()).then(|| args.remove(i))
    };
    let out = PathBuf::from(take("--out").unwrap_or_else(|| ".".into()));
    let data = PathBuf::from(take("--data").unwrap_or_else(|| {
        std::env::var("XDG_DATA_HOME").map(|d| format!("{d}/download")).unwrap_or_else(|_| format!("{}/.local/share/download", std::env::var("HOME").unwrap_or_default()))
    }));
    let probe = take("--probe");
    let jobs: usize = take("--jobs").map_or(3, |n| n.parse().unwrap_or_else(|_| die(2, "--jobs needs a number")));
    let limit: usize = take("--limit").map_or(20, |n| n.parse().unwrap_or_else(|_| die(2, "--limit needs a number")));
    let listen = take("--listen");
    let batch = take("--batch-file").or_else(|| take("-a")).map(|f| {
        let r = if f == "-" { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(&f) };
        r.unwrap_or_else(|e| die(2, format!("cannot read {f}: {e}")))
    });
    let mut flag = |name: &str| args.iter().position(|a| a == name).map(|i| args.remove(i)).is_some();
    let no_ffmpeg = flag("--no-ffmpeg");
    let json = flag("--json");
    let watch = flag("--watch");
    let pair = flag("--pair");
    if flag("--help") || flag("-h") {
        println!("{USAGE}");
        return;
    }
    if args.first().map(String::as_str) == Some("--sites") {
        return sites(json);
    }
    if let Some(u) = probe {
        return probe_url(&data, &u);
    }
    let sub = args.first().filter(|a| SUBCOMMANDS.contains(&a.as_str())).cloned();
    if sub.is_some() {
        args.remove(0);
    }
    let ffmpeg = if no_ffmpeg { None } else { finalize::find_ffmpeg() };
    let ctx = Ctx { out, data, jobs, ffmpeg, ui: Ui::new(json) };
    let one_arg = |args: &[String], what: &str| -> String {
        match args {
            [a] => a.clone(),
            _ => die(2, format!("{} takes {what}", sub.as_deref().unwrap_or_default())),
        }
    };
    match sub.as_deref() {
        Some("help") => println!("{USAGE}"),
        Some("sites") => sites(json),
        Some("probe") => probe_url(&ctx.data, &one_arg(&args, "one link")),
        Some("queue") if args.is_empty() => queue(&ctx, watch),
        Some("queue") => die(2, "queue takes no links; to save links, use `download get …`"),
        Some("history") => match args.as_slice() {
            [] => history(&ctx, limit),
            [c] if c == "clear" => clear_history(&ctx),
            _ => die(2, "history takes `clear` or nothing"),
        },
        Some(action @ ("pause" | "resume" | "retry" | "cancel" | "remove")) => control(&ctx, action, &args),
        Some("prefs") => prefs(&ctx, &args),
        Some("serve") => serve::run(&ctx, listen.as_deref(), pair),
        Some("paste") => {
            let text = clipboard().unwrap_or_else(|e| die(2, e));
            let links = download_engine::links::extract_links(&text);
            if links.is_empty() {
                die(2, "No link found on the clipboard");
            }
            // Only the links: words in copied text are not commands. Words on the command line still are.
            get(&ctx, links.into_iter().chain(args).collect::<Vec<_>>().join(" "))
        }
        Some("run") if !args.is_empty() => die(2, "run takes no links; to save links, use `download get …`"),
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
        println!("{}", Value::Array(v));
    } else {
        for (s, d) in extract::SITES {
            println!("{s}: {d}");
        }
    }
}

fn probe_url(data: &Path, url: &str) {
    download_engine::persist::init(data);
    match extract::extract(&Http::new(), url, &Options::default()) {
        Ok(x) => println!("{}", serde_json::to_string_pretty(&x).unwrap()),
        Err(e) => die(1, e),
    }
}

/// Only one process may own a data folder: the job store, its log and running downloads' cancel flags
/// live in that process. Read-only views load the store without the lock.
fn lock(data: &Path) -> File {
    std::fs::create_dir_all(data).unwrap_or_else(|e| die(1, format!("cannot create {}: {e}", data.display())));
    let f = File::options().create(true).truncate(false).write(true).open(data.join("lock")).unwrap_or_else(|e| die(1, format!("cannot open {}: {e}", data.join("lock").display())));
    match f.try_lock() {
        Ok(()) => f,
        Err(TryLockError::WouldBlock) => {
            eprintln!(
                "error: {} is in use by another download process (`download serve`, or a download still running). Stop it first, or use --data DIR.",
                data.display()
            );
            std::process::exit(75)
        }
        Err(TryLockError::Error(e)) => die(1, format!("cannot lock {}: {e}", data.display())),
    }
}

fn open(ctx: &Ctx) -> (File, Engine) {
    let guard = lock(&ctx.data);
    let caps = Caps { ffmpeg: ctx.ffmpeg.is_some(), ..Caps::default() };
    let engine = Engine::open(&ctx.data, caps).unwrap_or_else(|e| die(1, e));
    (guard, engine)
}

fn load(ctx: &Ctx) -> Store {
    Store::load(&ctx.data).unwrap_or_else(|e| die(1, e))
}

/// A job as scripts and the phone see it. `paths: false` gives file names only, for the network.
pub fn view(j: &Job, all: &[Job], paths: bool) -> Value {
    let files: Vec<String> = j
        .results
        .iter()
        .map(|r| if paths { r.clone() } else { Path::new(r).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() })
        .collect();
    let mut v = json!({
        "id": j.id, "kind": j.kind, "state": j.state, "url": j.url, "title": j.title, "site": j.site,
        "progress": j.progress, "bytes": j.bytes, "live": j.live, "error": j.error, "files": files,
        "options": j.options, "parent": j.parent, "index": j.index, "created": j.created, "updated": j.updated,
    });
    if j.kind == Kind::Playlist {
        let items: Vec<&Job> = all.iter().filter(|c| c.parent == Some(j.id)).collect();
        let count = |s: State| items.iter().filter(|c| c.state == s).count();
        v["items"] = json!({ "total": items.len(), "saved": count(State::Done), "failed": count(State::Failed) });
    }
    v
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
            self.ctx.ui.out(&json!({ "event": event, "job": view(j, &all, true) }).to_string());
        }
    }

    pub fn finish(&self, id: u64) {
        let ui = &self.ctx.ui;
        let Some(j) = self.engine.jobs().into_iter().find(|j| j.id == id) else { return };
        match j.state {
            State::Downloaded => match self.engine.finalize_local(id, &self.ctx.out, self.ctx.ffmpeg.as_deref()) {
                Ok(result) => {
                    if !j.missing_subtitles.is_empty() {
                        ui.note(Level::Warn, &format!("#{id} warning: could not save subtitles for {}", j.missing_subtitles.join(", ")));
                    }
                    if let Some(note) = result.note {
                        ui.note(Level::Info, &format!("#{id}: {note}"));
                    }
                    ui.saved();
                    if ui.json {
                        self.event("done", id);
                    } else {
                        result.files.iter().for_each(|f| ui.out(f));
                    }
                }
                Err(e) => {
                    self.failed.store(true, Ordering::Relaxed);
                    ui.note(Level::Fail, &format!("#{id}: finalise failed: {e}"));
                    if ui.json {
                        self.event("failed", id);
                    }
                }
            },
            State::Failed => {
                self.failed.store(true, Ordering::Relaxed);
                ui.note(Level::Fail, &format!("#{id} failed: {}", j.error.unwrap_or_default()));
                if ui.json {
                    self.event("failed", id);
                }
            }
            // Running: another worker already picked up the retry.
            State::Queued | State::Running => {
                ui.note(Level::Info, &format!("#{id} will retry: {}", j.error.unwrap_or_default()));
                if ui.json {
                    self.event("retry", id);
                }
            }
            s => {
                ui.note(Level::Info, &format!("#{id} {:?}: {}", s, j.title.unwrap_or_default()));
                if ui.json {
                    self.event("state", id);
                }
            }
        }
    }
}

/// Queue the links in `text`, then run the queue.
fn get(ctx: &Ctx, text: String) {
    let (_guard, engine) = open(ctx);
    if !text.trim().is_empty() {
        match engine.submit(&text, &engine.prefs()) {
            Ok(jobs) => {
                for j in &jobs {
                    if ctx.ui.json {
                        ctx.ui.out(&json!({ "event": "queued", "job": view(j, &[], true) }).to_string());
                    } else if ctx.ui.tty {
                        ctx.ui.note(Level::Info, &format!("+ #{}  {}  · {}", j.id, j.url, ctx.ui.options(&j.options)));
                    } else {
                        eprintln!("queued #{} {} {:?}", j.id, j.url, j.options);
                    }
                }
            }
            Err(e) => die(2, e),
        }
    } else if ctx.ui.tty && !engine.has_work() && engine.ready().is_empty() {
        eprintln!("{USAGE}");
        return;
    }
    run(ctx, &engine)
}

/// Finalise what a previous run left downloaded, then run the queue until it is empty.
fn run(ctx: &Ctx, engine: &Engine) -> ! {
    let runner = Runner { engine, ctx, failed: AtomicBool::new(false) };
    engine.ready().iter().for_each(|j| runner.finish(j.id));
    catch_interrupt();
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                if INTERRUPTED.load(Ordering::Relaxed) {
                    ctx.ui.note(Level::Info, "stopping: live recordings are kept, other downloads resume next time (Ctrl-C again quits now)");
                    engine.stop_all();
                    return;
                }
                ctx.ui.tick(&engine.jobs());
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        engine.run_all(ctx.jobs, |id| runner.finish(id));
        done.store(true, Ordering::Relaxed);
    });
    ctx.ui.done();
    let code = if INTERRUPTED.load(Ordering::Relaxed) { 130 } else if runner.failed.into_inner() { 1 } else { 0 };
    std::process::exit(code);
}

fn waiting(st: &Store) -> Vec<&Job> {
    st.jobs.iter().filter(|j| !matches!(j.state, State::Done | State::Canceled) && j.kind == Kind::Download).collect()
}

fn queue(ctx: &Ctx, watch: bool) {
    let ui = &ctx.ui;
    if ui.json {
        let st = load(ctx);
        let v: Vec<Value> = waiting(&st).iter().map(|j| view(j, &st.jobs, true)).collect();
        return println!("{}", json!({ "jobs": v }));
    }
    let render = || {
        let st = load(ctx);
        let jobs = waiting(&st);
        if jobs.is_empty() { vec![ui.dim("  Nothing in the queue.")] } else { ui.table(&jobs) }
    };
    if !(watch && ui.tty) {
        return render().iter().for_each(|l| println!("{l}"));
    }
    loop {
        ui.redraw(&render());
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn home(p: &str) -> String {
    match std::env::var("HOME") {
        Ok(h) if !h.is_empty() && p.starts_with(&h) => format!("~{}", &p[h.len()..]),
        _ => p.to_string(),
    }
}

fn history(ctx: &Ctx, limit: usize) {
    let ui = &ctx.ui;
    let st = load(ctx);
    let mut done: Vec<&Job> = st.jobs.iter().filter(|j| matches!(j.state, State::Done | State::Failed | State::Canceled) && j.kind != Kind::Playlist).collect();
    done.sort_by_key(|j| std::cmp::Reverse((j.updated, j.id)));
    done.truncate(limit);
    if ui.json {
        let v: Vec<Value> = done.iter().map(|j| view(j, &st.jobs, true)).collect();
        return println!("{}", json!({ "jobs": v }));
    }
    if done.is_empty() {
        return println!("{}", ui.dim("  Nothing saved yet."));
    }
    let width = 56;
    for j in done {
        let title = j.title.clone().unwrap_or_else(|| j.url.clone());
        let meta = [j.site.clone(), Some(ui::age(j.updated))].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let (mark, detail) = match j.state {
            State::Done => ("✓".to_string(), j.results.iter().map(|r| home(r)).collect::<Vec<_>>().join("\n     ")),
            State::Failed => (ui.red("✕"), ui.red(&j.error.clone().unwrap_or_default())),
            _ => (ui.dim("–"), "canceled".into()),
        };
        let t = ui::fit(&title, width);
        println!("  {mark}  {t}{}  {}", " ".repeat(width.saturating_sub(ui::cells(&t))), ui.dim(&format!("#{} · {meta}", j.id)));
        if !detail.is_empty() {
            println!("     {}", if j.state == State::Failed { detail } else { ui.dim(&detail) });
        }
    }
}

fn clear_history(ctx: &Ctx) {
    let (_guard, engine) = open(ctx);
    let before = engine.jobs().len();
    engine.clear_finished();
    let n = before - engine.jobs().len();
    if ctx.ui.json {
        println!("{}", json!({ "cleared": n }));
    } else {
        eprintln!("{}", ctx.ui.dim(&format!("  Forgot {n} finished entries. Saved files are not touched.")));
    }
}

fn control(ctx: &Ctx, action: &str, args: &[String]) {
    if args.is_empty() {
        die(2, format!("{action} takes job numbers (see `download queue`) or `all`"));
    }
    let all = args.iter().any(|a| a == "all");
    let ids: Vec<u64> = args.iter().filter(|a| *a != "all").map(|a| a.trim_start_matches('#').parse().unwrap_or_else(|_| die(2, format!("not a job number: {a}")))).collect();
    let (_guard, engine) = open(ctx);
    let mut failed = false;
    let mut changed = 0;
    let targets: Vec<u64> = if all {
        engine.jobs().iter().filter(|j| j.parent.is_none() && j.kind != Kind::Import).map(|j| j.id).collect()
    } else {
        ids
    };
    for id in targets {
        match engine.control(id, action) {
            Ok(()) => {
                changed += 1;
                if ctx.ui.json {
                    ctx.ui.out(&json!({ "event": action, "id": id }).to_string());
                } else {
                    ctx.ui.note(Level::Info, &format!("{action} #{id}"));
                }
            }
            Err(_) if all => {}
            Err(e) => {
                failed = true;
                ctx.ui.note(Level::Fail, &format!("#{id}: {e}"));
            }
        }
    }
    if all && changed == 0 && !ctx.ui.json {
        ctx.ui.note(Level::Info, &format!("Nothing to {action}."));
    }
    if failed {
        std::process::exit(1);
    }
    // A resumed or retried job runs now, as `download run` would.
    if matches!(action, "resume" | "retry") && changed > 0 {
        run(ctx, &engine);
    }
}

fn prefs(ctx: &Ctx, args: &[String]) {
    let ui = &ctx.ui;
    let show = |o: &Options| {
        if ui.json {
            return println!("{}", serde_json::to_string(o).unwrap());
        }
        let playlist = match o.playlist {
            Some(true) => "whole playlist",
            Some(false) => "single item",
            None => "follow the link",
        };
        let rows = [
            ("mode", if o.mode == download_engine::Mode::Audio { "audio only".to_string() } else { "video".to_string() }),
            ("height", o.max_height.map_or("best".into(), |h| format!("up to {h}p"))),
            ("format", if o.compat { "compatible (H.264 + AAC)".into() } else { "original".into() }),
            ("subtitles", if o.subtitles { "saved when the site has them".into() } else { "off".into() }),
            ("playlists", playlist.into()),
        ];
        for (k, v) in rows {
            println!("  {}{v}", ui.dim(&format!("{k:<11}")));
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
            eprintln!("{}", ui.dim(&format!("  understood: {}", cmd.understood.join(", "))));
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
    Err("no clipboard tool found (install wl-clipboard or xclip), or pipe the text in: … | download paste".into())
}
