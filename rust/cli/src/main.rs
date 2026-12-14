//! Command-line front end over the shared engine, used for host testing and scripting.
//!
//!   download [--out DIR] [--data DIR] [--no-ffmpeg] <text with links and words like "720p" or "as music">
//!   download --probe <url>       print extractor output as JSON
//!   download --sites             print per-site status

use download_engine::{Caps, Engine, Options, State, extract, finalize, http::Http};
use std::path::PathBuf;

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
    let no_ffmpeg = args.iter().position(|a| a == "--no-ffmpeg").map(|i| args.remove(i)).is_some();
    if args.first().map(String::as_str) == Some("--sites") {
        for (s, d) in extract::SITES {
            println!("{s}: {d}");
        }
        return;
    }
    if let Some(u) = probe {
        match extract::extract(&Http::new(), &u, &Options::default()) {
            Ok(x) => println!("{}", serde_json::to_string_pretty(&x).unwrap()),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1)
            }
        }
        return;
    }
    let text = args.join(" ");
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
    let mut failed = false;
    while let Some(id) = engine.run_next() {
        for j in engine.ready() {
            match engine.finalize_local(j.id, &out, ffmpeg.as_deref()) {
                Ok(files) => files.iter().for_each(|f| println!("{f}")),
                Err(e) => eprintln!("#{}: finalise failed: {e}", j.id),
            }
        }
        if let Some(j) = engine.jobs().into_iter().find(|j| j.id == id) {
            match j.state {
                State::Failed => {
                    failed = true;
                    eprintln!("#{} failed: {}", j.id, j.error.unwrap_or_default())
                }
                State::Queued => eprintln!("#{} will retry: {}", j.id, j.error.unwrap_or_default()),
                s => eprintln!("#{} {:?}: {}", j.id, s, j.title.unwrap_or_default()),
            }
        }
    }
    std::process::exit(if failed { 1 } else { 0 });
}
