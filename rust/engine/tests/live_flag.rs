//! `Job::live` marks a recording from a live edge, so front ends can show it apart from a download
//! of unknown size.

use download_engine::{Caps, Engine, Options, State};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Serves `/v.m3u8`. A live playlist gains `#EXT-X-ENDLIST` 1.5 s after its first load, so the recording ends.
fn serve(live: bool) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let loads = Arc::new(AtomicUsize::new(0));
    let first = std::sync::OnceLock::new();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let mut r = BufReader::new(c.try_clone().unwrap());
            let mut line = String::new();
            r.read_line(&mut line).unwrap();
            while { let mut h = String::new(); r.read_line(&mut h).unwrap() > 2 } {}
            let path = line.split(' ').nth(1).unwrap_or("").to_string();
            let body = match path.as_str() {
                "/init" => "I".to_string(),
                p if p.starts_with("/s") => "A".to_string(),
                _ => {
                    let n = loads.fetch_add(1, Ordering::SeqCst);
                    let segs: String = (n..n + 4).map(|i| format!("#EXTINF:1,\ns{i}\n")).collect();
                    let end = if !live || first.get_or_init(std::time::Instant::now).elapsed().as_millis() > 1500 { "#EXT-X-ENDLIST\n" } else { "" };
                    format!("#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXT-X-MEDIA-SEQUENCE:{n}\n#EXT-X-MAP:URI=\"init\"\n{segs}{end}")
                }
            };
            let _ = write!(&c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    format!("{base}/v.m3u8")
}

fn run(live: bool) -> download_engine::Job {
    let dir = std::env::temp_dir().join(format!("dl-live-flag-{}-{live}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let engine = Engine::open(&dir, Caps::default()).unwrap();
    let job = engine.submit(&serve(live), &Options::default()).unwrap().remove(0);
    assert_eq!(engine.run_next(), Some(job.id));
    let job = engine.jobs().into_iter().find(|j| j.id == job.id).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    job
}

#[test]
fn live_recording_is_marked_and_a_finished_playlist_is_not() {
    let live = run(true);
    assert_eq!(live.state, State::Downloaded, "{:?}", live.error);
    assert!(live.live && live.progress == Some(1.0) && live.bytes > 0, "{live:?}");
    let vod = run(false);
    assert_eq!(vod.state, State::Downloaded, "{:?}", vod.error);
    assert!(!vod.live, "{vod:?}");
    let saved = serde_json::to_value(&vod).unwrap();
    assert!(saved.get("live").is_none(), "false is left out of the saved job: {saved}");
}
