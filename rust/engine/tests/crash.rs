//! Killed at any moment, or out of disk space: no job is lost or doubled, and what was saved is not fetched again.
#![cfg(target_os = "linux")]

use download_engine::jobs::{Job, Kind};
use download_engine::{Caps, Engine, ErrorCode, Options, State};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PART: usize = 4 << 20;
const BIG: usize = 5 * PART + 1234;
const SMALL: usize = 50_000;
const SEGMENTS: usize = 40;

fn body(path: &str) -> Vec<u8> {
    let n = if path.starts_with("/big") { BIG } else { SMALL };
    let seed = path.bytes().fold(7usize, |a, b| a * 31 % 65_521 + b as usize);
    (0..n).map(|i| ((i * 7 + seed + i / 251) % 251) as u8).collect()
}

/// What a request asked for: a part of a file (its index), or a whole segment.
type Asked = (String, usize);

struct Server {
    addr: String,
    /// Already on disk, so asking for it again is a mistake.
    kept: Arc<Mutex<HashSet<Asked>>>,
    again: Arc<Mutex<Vec<Asked>>>,
}

/// `before` runs for each media request, before it is answered.
fn serve(before: impl Fn(&Asked) + Send + Sync + 'static) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let server = Server { addr: listener.local_addr().unwrap().to_string(), kept: Arc::default(), again: Arc::default() };
    let (kept, again, before) = (server.kept.clone(), server.again.clone(), Arc::new(before));
    std::thread::spawn(move || {
        for sock in listener.incoming().flatten() {
            let (kept, again, before) = (kept.clone(), again.clone(), before.clone());
            std::thread::spawn(move || answer(sock, &kept, &again, &*before));
        }
    });
    server
}

fn answer(mut sock: TcpStream, kept: &Mutex<HashSet<Asked>>, again: &Mutex<Vec<Asked>>, before: &dyn Fn(&Asked)) -> Option<()> {
    let mut lines = BufReader::new(sock.try_clone().ok()?).lines();
    let path = lines.next()?.ok()?.split(' ').nth(1)?.to_string();
    let range = lines.map_while(Result::ok).take_while(|l| !l.is_empty()).filter_map(|l| {
        let (a, b) = l.to_ascii_lowercase().strip_prefix("range: bytes=")?.split_once('-').map(|(a, b)| (a.to_string(), b.to_string()))?;
        Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()))
    }).last();
    let text = match path.as_str() {
        "/feed.xml" => Some((0..5).map(|i| format!("<item><title>Item {i}</title><enclosure url=\"item{i}.bin\" type=\"x/y\"/></item>")).collect::<String>())
            .map(|items| ("application/rss+xml", format!("<rss><channel><title>List</title>{items}</channel></rss>"))),
        "/index.m3u8" => Some((0..SEGMENTS).map(|i| format!("#EXTINF:2,\n{i}.ts\n")).collect::<String>())
            .map(|segs| ("application/vnd.apple.mpegurl", format!("#EXTM3U\n#EXT-X-TARGETDURATION:2\n#EXT-X-PLAYLIST-TYPE:VOD\n{segs}#EXT-X-ENDLIST\n"))),
        _ => None,
    };
    if let Some((kind, text)) = text {
        return write!(sock, "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).ok();
    }
    let data = body(&path);
    let (a, b) = range.map_or((0, data.len() - 1), |(a, b)| (a, b.unwrap_or(data.len() - 1).min(data.len() - 1)));
    // The whole file is only asked for to read its headers.
    if range.is_some() || path.ends_with(".ts") {
        let asked = (path.clone(), a / PART);
        before(&asked);
        if kept.lock().unwrap().contains(&asked) {
            again.lock().unwrap().push(asked);
        }
    }
    let head = if range.is_some() { format!("206 Partial Content\r\nContent-Range: bytes {a}-{b}/{}", data.len()) } else { "200 OK".into() };
    write!(sock, "HTTP/1.1 {head}\r\nContent-Type: application/octet-stream\r\nETag: \"{path}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b + 1 - a).ok()?;
    for piece in data[a..=b].chunks(512 * 1024) {
        std::thread::sleep(Duration::from_millis(4));
        sock.write_all(piece).ok()?;
    }
    Some(())
}

/// What the records in the work folders say is saved.
fn on_disk(dir: &Path) -> HashSet<Asked> {
    let mut out = HashSet::new();
    let files = std::fs::read_dir(dir.join("work")).into_iter().flatten().flatten().flat_map(|job| std::fs::read_dir(job.path()).into_iter().flatten().flatten());
    for f in files.map(|e| e.path()) {
        let text = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
        match f.extension().and_then(|e| e.to_str()) {
            Some("parts") => {
                let origin = text(&f.with_extension("origin"));
                let Some(path) = origin.lines().nth(1).map(|tag| tag.trim_matches('"').to_string()) else { continue };
                let record = text(&f);
                let whole = &record[..record.rfind(' ').map_or(0, |i| i + 1)];
                out.extend(whole.split_whitespace().map(|i| (path.clone(), i.parse().unwrap())));
            }
            Some("state") => {
                let done = text(&f).split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
                out.extend((0..done).map(|i: usize| (format!("/{i}.ts"), 0)));
            }
            _ => {}
        }
    }
    out
}

fn saved(job: &Job) -> Vec<u8> {
    std::fs::read(&job.output.as_ref().unwrap().parts[0].path).unwrap()
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("download-crash-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// This test binary, running only the ignored test `name`.
fn child(name: &str) -> Command {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--exact", name, "--ignored", "--nocapture"]);
    c
}

#[test]
fn killed_at_any_moment() {
    let dir = temp("kill");
    let server = serve(|_| {});
    let mut told: HashMap<u64, String> = HashMap::new();
    for round in 0..40u64 {
        *server.kept.lock().unwrap() = on_disk(&dir);
        let mut c = child("kill_child").env("CRASH_DIR", &dir).env("CRASH_ADDR", &server.addr).env("CRASH_ROUND", round.to_string()).stdout(Stdio::piped()).spawn().unwrap();
        let mut stdout = BufReader::new(c.stdout.take().unwrap());
        let mut out = String::new();
        // Up to 310 ms, in no order, after one of: its start, its store opening, its first accepted link.
        let mark = ["", "opened\n", " saved\n", " saved\n"][round as usize % 4];
        while !out.contains(mark) && stdout.read_line(&mut out).unwrap() > 0 {}
        std::thread::sleep(Duration::from_millis(round * 97 % 40 * 8));
        c.kill().unwrap(); // SIGKILL
        stdout.read_to_string(&mut out).unwrap();
        c.wait().unwrap();
        for line in out.lines().filter(|l| l.ends_with(" saved")) {
            let mut words = line.rsplit(' ').skip(1);
            let (url, id) = (words.next().unwrap(), words.next().unwrap());
            told.insert(id.parse().unwrap(), url.to_string());
        }
    }
    eprintln!("{} links accepted", told.len());
    assert!(told.len() > 20, "the child got far enough to add links ({})", told.len());

    *server.kept.lock().unwrap() = on_disk(&dir);
    let engine = Engine::open(&dir, Caps::default()).unwrap();
    engine.run_all(4, |_| {});
    let jobs = engine.jobs();
    let ids: HashSet<u64> = jobs.iter().map(|j| j.id).collect();
    assert_eq!(ids.len(), jobs.len(), "an ID is used twice");
    for (id, url) in &told {
        assert!(jobs.iter().any(|j| j.id == *id && j.url == *url), "job {id} ({url}) was accepted and is gone");
    }
    let lists: Vec<&Job> = jobs.iter().filter(|j| j.kind == Kind::Playlist).collect();
    assert!(!lists.is_empty());
    for list in &lists {
        let mut items: Vec<_> = jobs.iter().filter(|j| j.parent == Some(list.id)).map(|j| j.index.unwrap()).collect();
        items.sort_unstable();
        assert_eq!(items, [1, 2, 3, 4, 5], "items of list {}", list.id);
    }
    assert!(jobs.iter().all(|j| j.parent.is_none_or(|p| lists.iter().any(|l| l.id == p))), "an item without its list");
    for j in jobs.iter().filter(|j| j.kind != Kind::Playlist) {
        assert_eq!(j.state, State::Downloaded, "{}: {:?}", j.url, j.error);
        let path = j.url.strip_prefix(&format!("http://{}", server.addr)).unwrap();
        let want = if path == "/index.m3u8" { (0..SEGMENTS).flat_map(|i| body(&format!("/{i}.ts"))).collect() } else { body(path) };
        assert!(saved(j) == want, "{path} is damaged");
    }
    let again = server.again.lock().unwrap();
    assert!(again.is_empty(), "saved bytes were asked for again: {again:?}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "started by killed_at_any_moment"]
fn kill_child() {
    let (Ok(dir), Ok(addr), Ok(round)) = (std::env::var("CRASH_DIR"), std::env::var("CRASH_ADDR"), std::env::var("CRASH_ROUND")) else { return };
    let engine = Engine::open(Path::new(&dir), Caps::default()).unwrap();
    println!("opened");
    std::thread::scope(|s| {
        s.spawn(|| {
            let first = ["big.bin", "index.m3u8", "feed.xml"].map(|n| n.replace(".bin", &format!("{round}.bin")));
            let first = first.into_iter().filter(|n| round.parse::<u64>().unwrap() % 8 == 0 || (n == "feed.xml" && round.ends_with('5')));
            for name in first.chain((0..3).map(|i| format!("small{round}-{i}.bin"))) {
                let url = format!("http://{addr}/{name}");
                let job = engine.submit(&url, &Options::default()).unwrap().remove(0);
                println!("{} {url} saved", job.id); // accepted: from here on it must survive
            }
        });
        s.spawn(|| engine.run_all(4, |_| {}));
    });
    std::thread::sleep(Duration::from_secs(60)); // until killed
}

/// Runs in a mount namespace of its own, on a small disk that another program fills up.
#[test]
fn a_full_disk_keeps_what_was_saved() {
    let dir = temp("full");
    let out = Command::new("unshare").args(["-rm", "sh", "-c", "mount -t tmpfs -o size=70m tmpfs \"$0\" && exec \"$@\""]).arg(&dir)
        .arg(std::env::current_exe().unwrap()).args(["--exact", "full_child", "--ignored", "--nocapture"]).env("CRASH_DIR", &dir).output();
    let _ = std::fs::remove_dir_all(&dir);
    match out {
        Ok(o) if o.status.success() => assert!(String::from_utf8_lossy(&o.stdout).contains("1 passed")),
        Ok(o) if !String::from_utf8_lossy(&o.stdout).contains("running 1 test") => eprintln!("skipped: no mount namespace here"),
        Err(e) => eprintln!("skipped: {e}"),
        Ok(o) => panic!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)),
    }
}

#[test]
#[ignore = "started by a_full_disk_keeps_what_was_saved"]
fn full_child() {
    let Ok(dir) = std::env::var("CRASH_DIR").map(PathBuf::from) else { return };
    let filler = dir.join("filler");
    for (name, late) in [("big.bin", ("/big.bin", 3)), ("index.m3u8", ("/20.ts", 0))] {
        let fill = filler.clone();
        let server = serve(move |(path, part)| {
            if (path.as_str(), *part) == late {
                std::thread::sleep(Duration::from_millis(300)); // the ones before it are saved by now
                if let Ok(mut f) = std::fs::File::create(&fill) {
                    while f.write_all(&[1; 4096]).is_ok() {}
                }
            }
        });
        let data = dir.join(name);
        let mut engine = Engine::open(&data, Caps::default()).unwrap();
        let id = engine.submit(&format!("http://{}/{name}", server.addr), &Options::default()).unwrap()[0].id;
        engine.run_next();
        let job = engine.jobs().remove(0);
        assert_eq!((job.state, job.error_code), (State::Failed, Some(ErrorCode::DiskFull)), "{name}: {:?}", job.error);
        let kept = on_disk(&data);
        assert!(kept.len() > 1, "{name}: {kept:?}");
        *server.kept.lock().unwrap() = kept;

        drop(engine);
        engine = Engine::open(&data, Caps::default()).expect("opens on a full disk");
        assert_eq!(engine.jobs().len(), 1);
        std::fs::remove_file(&filler).unwrap();
        engine.control(id, "retry").unwrap();
        std::fs::create_dir(&filler).unwrap(); // no filling up this time
        engine.run_next();
        std::fs::remove_dir(&filler).unwrap();
        let job = engine.jobs().remove(0);
        assert_eq!(job.state, State::Downloaded, "{name}: {:?}", job.error);
        let want: Vec<u8> = if name == "big.bin" { body("/big.bin") } else { (0..SEGMENTS).flat_map(|i| body(&format!("/{i}.ts"))).collect() };
        assert!(saved(&job) == want, "{name} is damaged");
        assert_eq!(*server.again.lock().unwrap(), [], "{name}: saved bytes were asked for again");
        std::fs::remove_dir_all(&data).unwrap();
    }
}
