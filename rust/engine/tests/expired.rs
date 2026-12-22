use download_engine::{Caps, Engine, ErrorCode, Options, State};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

const PART: usize = 4 << 20;
const LIMIT: Duration = Duration::from_secs(10);
static OLD: [u8; PART] = [1; PART];
static NEW: [u8; PART] = [2; PART];

struct Fixture {
    dir: PathBuf,
    listener: Option<(std::net::SocketAddr, Arc<AtomicBool>, thread::JoinHandle<()>)>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some((addr, stop, listener)) = self.listener.take() {
            stop.store(true, SeqCst);
            let _ = TcpStream::connect(addr);
            let _ = listener.join();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn reply(sock: &mut TcpStream, status: &str, headers: &str, len: usize) -> io::Result<()> {
    write!(sock, "HTTP/1.1 {status}\r\n{headers}Content-Length: {len}\r\nConnection: close\r\n\r\n")
}

#[derive(Clone, Copy, PartialEq)]
enum Case { Same, Changed, Twice, Refused }

fn serve(mut sock: TcpStream, case: Case, hits: &AtomicUsize, drained: &(Mutex<bool>, Condvar), resumed: &AtomicBool) -> io::Result<()> {
    let first_refused = case == Case::Refused;
    let changed = matches!(case, Case::Changed | Case::Refused);
    sock.set_read_timeout(Some(LIMIT))?;
    sock.set_write_timeout(Some(LIMIT))?;
    let mut reader = BufReader::new(sock.try_clone()?);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let path = request.split_whitespace().nth(1).unwrap_or("");
    let (mut range, mut if_range) = (None, None);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        if line.trim().is_empty() { break; }
        if let Some((key, value)) = line.trim().split_once(':') {
            if key.eq_ignore_ascii_case("Range") {
                range = value.trim().strip_prefix("bytes=").and_then(|s| s.split_once('-'))
                    .and_then(|(start, end)| Some((start.parse::<usize>().ok()?, end.parse::<usize>().ok())));
            }
            if key.eq_ignore_ascii_case("If-Range") { if_range = Some(value.trim().to_owned()); }
        }
    }

    if path == "/page" {
        let media = if hits.fetch_add(1, SeqCst) == 0 { "old" } else { "new" };
        let html = format!("<title>Clip</title><video src=\"http://{}/{media}.mp4\"></video>", sock.local_addr()?);
        reply(&mut sock, "200 OK", "Content-Type: text/html\r\n", html.len())?;
        return sock.write_all(html.as_bytes());
    }

    let fresh = path == "/new.mp4";
    let (start, end) = range.unwrap_or((0, None));
    if (!fresh && (first_refused || start >= PART)) || (fresh && case == Case::Twice && start >= PART) {
        if !fresh && !first_refused {
            // Let the client finish reading the first part before reporting expiry on part 1.
            let (lock, gate) = drained;
            let (done, _) = gate.wait_timeout_while(lock.lock().unwrap(), LIMIT, |done| !*done).unwrap();
            if !*done { return reply(&mut sock, "500 Drain timeout", "", 0); }
        }
        let status = if !fresh && matches!(case, Case::Same | Case::Twice) { "403 Forbidden" } else { "410 Gone" };
        return reply(&mut sock, status, "", 0);
    }

    let (tag, len) = if fresh && changed { ("\"v2\"", PART + (1 << 20) + 12_295) } else { ("\"v1\"", PART + (2 << 20)) };
    let partial = range.is_some() && if_range.as_deref().is_none_or(|value| value == tag);
    let (start, stop) = if partial { (start, end.unwrap_or(len - 1).min(len - 1) + 1) } else { (0, len) };
    if start >= stop { return reply(&mut sock, "416 Range Not Satisfiable", &format!("Content-Range: bytes */{len}\r\n"), 0); }
    let mut headers = format!("ETag: {tag}\r\n");
    let status = if partial {
        headers.push_str(&format!("Content-Range: bytes {start}-{}/{len}\r\n", stop - 1));
        "206 Partial Content"
    } else { "200 OK" };
    reply(&mut sock, status, headers.as_str(), stop - start)?;
    if fresh && partial && start == PART && if_range.as_deref() == Some("\"v1\"") { resumed.store(true, SeqCst); }
    let prefix = if fresh { &NEW } else { &OLD };
    let suffix = if fresh && changed { &NEW } else { &OLD };
    if start < PART { sock.write_all(&prefix[start..stop.min(PART)])?; }
    if stop > PART { sock.write_all(&suffix[start.saturating_sub(PART)..stop - PART])?; }
    if !fresh && partial && start == 0 && stop == PART {
        sock.shutdown(Shutdown::Write)?;
        if reader.read(&mut [0; 1])? == 0 {
            *drained.0.lock().unwrap() = true;
            drained.1.notify_all();
        }
    }
    Ok(())
}

fn run(name: &str, case: Case) {
    let changed = matches!(case, Case::Changed | Case::Refused);
    let mut fixture = Fixture {
        dir: std::env::temp_dir().join(format!("download-expired-{}-{name}", std::process::id())),
        listener: None,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let state = Arc::new((AtomicUsize::new(0), (Mutex::new(false), Condvar::new()), AtomicBool::new(false)));
    let server = state.clone();
    let stop = Arc::new(AtomicBool::new(false));
    fixture.listener = Some((addr, stop.clone(), thread::spawn(move || thread::scope(|scope| {
        for sock in listener.incoming().map_while(Result::ok) {
            if stop.load(SeqCst) { break; }
            let (hits, drained, resumed) = &*server;
            scope.spawn(move || { let _ = serve(sock, case, hits, drained, resumed); });
        }
    }))));
    let engine = Engine::open(&fixture.dir, Caps::default()).unwrap();
    engine.submit(&format!("http://{addr}/page"), &Options::default()).unwrap();
    engine.run_next().expect("queued job");
    assert_eq!(state.0.load(SeqCst), 2, "the page is read again for a fresh address");
    if case == Case::Twice {
        let job = engine.jobs().remove(0);
        assert_eq!((job.state, job.attempts, job.error_code), (State::Queued, 1, Some(ErrorCode::Refused)), "tried again later");
    } else {
        let ready = engine.ready();
        assert_eq!(ready.len(), 1, "expected one finished job");
        let data = std::fs::read(&ready[0].output.as_ref().unwrap().parts[0].path).unwrap();
        let (len, byte) = if changed { (PART + (1 << 20) + 12_295, 2) } else { (PART + (2 << 20), 1) };
        assert_eq!((data.len(), ready[0].bytes), (len, len as u64));
        assert_eq!(data.iter().position(|&value| value != byte), None, "first wrong byte");
        if !changed { assert!(state.2.load(SeqCst), "part 1 must resume with If-Range"); }
    }
}

#[test]
fn unchanged_file_keeps_old_prefix() { run("same", Case::Same); }

#[test]
fn changed_file_replaces_old_prefix() { run("changed", Case::Changed); }

#[test]
fn second_expired_link_waits() { run("twice", Case::Twice); }

#[test]
fn immediate_refusal_gets_a_fresh_address() { run("refused", Case::Refused); }

/// Playlists and segments at an address that stops working: the page is read again, once, and segments
/// already saved are not. `dead` says which paths of the first address are refused.
fn stream(name: &str, dead: fn(&str) -> bool) {
    const SEGMENTS: usize = 6;
    let dir = std::env::temp_dir().join(format!("download-expired-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = asked.clone();
    thread::spawn(move || for mut sock in listener.incoming().flatten() {
        let log = log.clone();
        thread::spawn(move || {
            let mut lines = BufReader::new(sock.try_clone().unwrap()).lines();
            let Some(Ok(request)) = lines.next() else { return };
            let path = request.split(' ').nth(1).unwrap().to_string();
            let _ = lines.map_while(Result::ok).take_while(|l| !l.is_empty()).count();
            let pages = { let mut l = log.lock().unwrap(); l.push(path.clone()); l.iter().filter(|p| *p == "/page").count() };
            let (kind, body) = match path.rsplit_once('/').unwrap() {
                (_, "page") => ("text/html", format!("<title>Clip</title><video src=\"http://{addr}/{pages}/index.m3u8\"></video>")),
                _ if path.starts_with("/1/") && dead(&path) => return drop(reply(&mut sock, "403 Forbidden", "", 0)),
                (_, "index.m3u8") => {
                    let segments: String = (0..SEGMENTS).map(|i| format!("#EXTINF:2,\n{i}.ts\n")).collect();
                    ("application/vnd.apple.mpegurl", format!("#EXTM3U\n#EXT-X-TARGETDURATION:2\n#EXT-X-PLAYLIST-TYPE:VOD\n{segments}#EXT-X-ENDLIST\n"))
                }
                (_, segment) => ("video/mp2t", segment.repeat(1000)),
            };
            let _ = reply(&mut sock, "200 OK", &format!("Content-Type: {kind}\r\n"), body.len()).and_then(|_| sock.write_all(body.as_bytes()));
        });
    });
    let engine = Engine::open(&dir, Caps::default()).unwrap();
    engine.submit(&format!("http://{addr}/page"), &Options::default()).unwrap();
    engine.run_next().expect("queued job");
    let job = engine.jobs().remove(0);
    assert_eq!((job.state, &job.error, job.attempts), (State::Downloaded, &None, 0));
    let output = job.output.unwrap();
    let expected = output.expected_media.unwrap();
    assert_eq!((expected.video, expected.audio), (true, false), "a video that turns out to have no sound is saved");
    let data = std::fs::read_to_string(&output.parts[0].path).unwrap();
    assert!(data == (0..SEGMENTS).map(|i| format!("{i}.ts").repeat(1000)).collect::<String>());
    let asked = asked.lock().unwrap();
    assert_eq!(asked.iter().filter(|p| *p == "/page").count(), 2, "{asked:?}");
    for i in 0..SEGMENTS {
        let old = format!("/1/{i}.ts");
        assert_eq!(asked.contains(&format!("/2/{i}.ts")), !asked.contains(&old) || dead(&old), "segment {i}: {asked:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_refused_playlist_is_fetched_from_a_fresh_address() { stream("playlist", |p| p.ends_with(".m3u8")); }

#[test]
fn refused_segments_continue_from_a_fresh_address() { stream("segments", |p| ["3.ts", "4.ts", "5.ts"].iter().any(|s| p.ends_with(s))); }
