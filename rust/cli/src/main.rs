//! Command-line front end over the shared engine, used for host testing and scripting.
//!
//!   download [--out DIR] [--data DIR] [--jobs N] [--batch-file FILE] [--no-ffmpeg] <text with links and words like "720p" or "as music">
//!            --jobs N: downloads at once (playlist items too), default 3; --batch-file: links one per line ("-" = stdin)
//!   download --probe <url>       print extractor output as JSON
//!   download --sites             print per-site status
//!
//! Live streams record until they end; Ctrl-C stops the recording and keeps it (a second Ctrl-C quits at once).

use download_engine::{Caps, Engine, Options, State, extract, finalize, http::Http};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn on_interrupt(_: libc::c_int) {
    if INTERRUPTED.swap(true, Ordering::Relaxed) {
        unsafe { libc::_exit(130) }
    }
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
    let jobs: usize = take("--jobs").map_or(3, |n| n.parse().unwrap_or_else(|_| {
        eprintln!("error: --jobs needs a number");
        std::process::exit(2)
    }));
    let batch = take("--batch-file").or_else(|| take("-a")).map(|f| {
        let r = if f == "-" { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(&f) };
        r.unwrap_or_else(|e| {
            eprintln!("error: cannot read {f}: {e}");
            std::process::exit(2)
        })
    });
    let no_ffmpeg = args.iter().position(|a| a == "--no-ffmpeg").map(|i| args.remove(i)).is_some();
    if args.first().map(String::as_str) == Some("--sites") {
        for (s, d) in extract::SITES {
            println!("{s}: {d}");
        }
        return;
    }
    if let Some(u) = probe {
        download_engine::persist::init(&data);
        match extract::extract(&Http::new(), &u, &Options::default()) {
            Ok(x) => println!("{}", serde_json::to_string_pretty(&x).unwrap()),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1)
            }
        }
        return;
    }
    // Batch-file lines are links; '#' starts a comment, as in yt-dlp's --batch-file.
    let lines = batch.iter().flat_map(|b| b.lines()).map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    let text = lines.chain(args.iter().map(String::as_str)).collect::<Vec<_>>().join(" ");
    let ffmpeg = if no_ffmpeg { None } else { finalize::find_ffmpeg() };
    let caps = Caps { ffmpeg: ffmpeg.is_some(), ..Caps::default() };
    let engine = Engine::open(&data, caps).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        std::process::exit(1)
    });
    if !text.trim().is_empty() {
        match engine.submit(&text, &engine.prefs()) {
            Ok(jobs) => jobs.iter().for_each(|j| eprintln!("queued #{} {} {:?}", j.id, j.url, j.options)),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(2)
            }
        }
    }
    let failed = AtomicBool::new(false);
    // Jobs a previous run downloaded but did not finalise run first, then the queue.
    let ids: Vec<u64> = engine.ready().iter().map(|j| j.id).collect();
    let finish = |id: u64| {
        if let Some(j) = engine.jobs().into_iter().find(|j| j.id == id) {
            match j.state {
                State::Downloaded => match engine.finalize_local(id, &out, ffmpeg.as_deref()) {
                    Ok(result) => {
                        if !j.missing_subtitles.is_empty() {
                            eprintln!("#{id} warning: could not save subtitles for {}", j.missing_subtitles.join(", "));
                        }
                        if let Some(note) = result.note {
                            eprintln!("#{id}: {note}");
                        }
                        result.files.iter().for_each(|f| println!("{f}"));
                    }
                    Err(e) => {
                        failed.store(true, Ordering::Relaxed);
                        eprintln!("#{id}: finalise failed: {e}")
                    }
                },
                State::Failed => {
                    failed.store(true, Ordering::Relaxed);
                    eprintln!("#{id} failed: {}", j.error.unwrap_or_default())
                }
                // Running: another worker already picked up the retry.
                State::Queued | State::Running => eprintln!("#{id} will retry: {}", j.error.unwrap_or_default()),
                s => eprintln!("#{id} {:?}: {}", s, j.title.unwrap_or_default()),
            }
        }
    };
    ids.into_iter().for_each(&finish);
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGINT, on_interrupt as *const () as libc::sighandler_t);
    }
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                if INTERRUPTED.load(Ordering::Relaxed) {
                    eprintln!("stopping: live recordings are kept, other downloads resume next time (Ctrl-C again quits now)");
                    engine.stop_all();
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        });
        engine.run_all(jobs, finish);
        done.store(true, Ordering::Relaxed);
    });
    let code = if INTERRUPTED.load(Ordering::Relaxed) { 130 } else if failed.into_inner() { 1 } else { 0 };
    std::process::exit(code);
}
