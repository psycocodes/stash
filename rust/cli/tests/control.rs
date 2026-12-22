//! Queue controls from a second process while another owns the data folder: `download serve`, or a
//! `download get` still running. Real binaries, scratch folders, a local server that sends a file
//! slowly so the download is still running when the controls arrive. No internet is used.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_download");

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> Scratch {
    let d = std::env::temp_dir().join(format!("dl-control-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("out")).unwrap();
    Scratch(d)
}

struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Serves `/slow.bin`: 4 MiB sent 2 KiB at a time, so a download runs for about a minute.
fn slow_server() -> String {
    server(Arc::new(AtomicBool::new(true)))
}

/// `slow_server` until `slow` is cleared; then the file comes at once.
fn server(slow: Arc<AtomicBool>) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let slow = slow.clone();
            std::thread::spawn(move || {
                let mut r = BufReader::new(c.try_clone().unwrap());
                while {
                    let mut h = String::new();
                    r.read_line(&mut h).unwrap_or(0) > 2
                } {}
                let total = 4 << 20;
                if write!(&c, "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n").is_err() {
                    return;
                }
                for _ in 0..total / 2048 {
                    if (&c).write_all(&[b'x'; 2048]).is_err() {
                        return;
                    }
                    if slow.load(Ordering::Relaxed) {
                        std::thread::sleep(Duration::from_millis(30));
                    }
                }
            });
        }
    });
    format!("http://{addr}/slow.bin")
}

fn cli(data: &Path, args: &[&str]) -> Output {
    Command::new(BIN).args(args).arg("--data").arg(data).stdin(Stdio::null()).output().unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// The state of job `id` as `download queue --json` / `history --json` see it (read without the lock).
fn state(data: &Path, id: u64) -> String {
    for view in ["queue", "history"] {
        let o = cli(data, &[view, "--json"]);
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        if let Some(j) = v["jobs"].as_array().unwrap().iter().find(|j| j["id"] == id) {
            return j["state"].as_str().unwrap().to_string();
        }
    }
    "missing".into()
}

fn wait_for(what: &str, mut f: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !f() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn control_dir_is_empty(data: &Path) -> bool {
    std::fs::read_dir(data.join("control")).map(|d| d.count() == 0).unwrap_or(true)
}

#[test]
fn controls_reach_download_serve() {
    let dir = scratch("serve");
    let data = dir.0.join("data");
    let mut child = Command::new(BIN)
        .args(["serve", "--listen", "127.0.0.1:0", "--no-ffmpeg", "--jobs", "2", "--pair", "--data"])
        .arg(&data)
        .arg("--out")
        .arg(dir.0.join("out"))
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let server = Kill(child);
    let mut token = String::new();
    let addr = loop {
        let l = lines.next().unwrap().unwrap();
        if let Some(t) = l.strip_prefix("token ") {
            token = t.to_string();
        } else if let Some(a) = l.strip_prefix("listening http://") {
            break a.to_string();
        }
    };
    std::thread::spawn(move || lines.for_each(drop));

    // Queue two slow downloads through the phone route.
    let url = slow_server();
    let mut ids = vec![];
    for _ in 0..2 {
        let body = format!(r#"{{"url":"{url}"}}"#);
        let mut s = std::net::TcpStream::connect(&addr).unwrap();
        write!(s, "POST /v1/downloads HTTP/1.1\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        let mut resp = String::new();
        std::io::Read::read_to_string(&mut s, &mut resp).unwrap();
        let v: serde_json::Value = serde_json::from_str(resp.split_once("\r\n\r\n").unwrap().1).unwrap();
        ids.push(v["job"]["id"].as_u64().unwrap());
    }
    let (a, b) = (ids[0], ids[1]);
    wait_for("both running", || state(&data, a) == "running" && state(&data, b) == "running");

    // pause from another process: serve does it and says so.
    let o = cli(&data, &["pause", &a.to_string()]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stderr).contains("done by `download serve`"), "{}", text(&o.stderr));
    wait_for("paused", || state(&data, a) == "paused");
    assert_eq!(state(&data, b), "running", "only the one asked for");

    // resume: serve runs it again.
    let o = cli(&data, &["resume", &format!("#{a}")]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    wait_for("running again", || state(&data, a) == "running");

    // Errors come back per job, with the usual exit codes.
    let o = cli(&data, &["pause", "999"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stderr).contains("No such job"), "{}", text(&o.stderr));
    for bad in [&["pause", "abc"][..], &["pause", "0"], &["pause", "1", "all"], &["pause"]] {
        let o = cli(&data, bad);
        assert_eq!(o.status.code(), Some(2), "{bad:?}: {}", text(&o.stderr));
    }

    // `all` with --json: one stable event line per job.
    let o = cli(&data, &["cancel", "all", "--json"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let events: Vec<serde_json::Value> = text(&o.stdout).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let mut canceled: Vec<u64> = events.iter().map(|e| e["id"].as_u64().unwrap()).collect();
    canceled.sort();
    assert_eq!(canceled, vec![a, b]);
    assert!(events.iter().all(|e| e["event"] == "cancel"), "{events:?}");
    wait_for("canceled", || state(&data, a) == "canceled" && state(&data, b) == "canceled");

    // A request file that is not a request gets an error answer, and nothing is left behind.
    let d = data.join("control");
    std::fs::write(d.join("00000000000000000001-1-abcdef01.req"), br#"{"v":1,"action":"rm -rf","ids":[1]}"#).unwrap();
    wait_for("refusal", || d.join("00000000000000000001-1-abcdef01.reply").exists());
    let r: serde_json::Value = serde_json::from_slice(&std::fs::read(d.join("00000000000000000001-1-abcdef01.reply")).unwrap()).unwrap();
    assert!(r["error"].as_str().unwrap().contains("unknown action"), "{r}");
    std::fs::remove_file(d.join("00000000000000000001-1-abcdef01.reply")).unwrap();
    assert!(control_dir_is_empty(&data));
    drop(server);
}

#[test]
fn controls_reach_a_running_download() {
    let dir = scratch("run");
    let data = dir.0.join("data");
    let url = slow_server();
    let get = Command::new(BIN)
        .args(["get", &url, "--no-ffmpeg", "--json", "--data"])
        .arg(&data)
        .arg("--out")
        .arg(dir.0.join("out"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut get = Kill(get);
    wait_for("running", || state(&data, 1) == "running");

    let o = cli(&data, &["pause", "1"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stderr).contains("done by the download already running"), "{}", text(&o.stderr));

    // With nothing left to run, `download get` ends normally and lets go of the folder.
    let deadline = Instant::now() + Duration::from_secs(20);
    let status = loop {
        if let Some(s) = get.0.try_wait().unwrap() {
            break s;
        }
        assert!(Instant::now() < deadline, "download get did not finish after its only job was paused");
        std::thread::sleep(Duration::from_millis(100));
    };
    assert_eq!(status.code(), Some(0));
    assert_eq!(state(&data, 1), "paused");
    let mut stderr = String::new();
    std::io::Read::read_to_string(get.0.stderr.as_mut().unwrap(), &mut stderr).unwrap();
    assert!(stderr.contains("pause #1 (asked by another process)"), "{stderr}");

    // Now nobody owns the folder: the same command does the work itself.
    let o = cli(&data, &["cancel", "1"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(!text(&o.stderr).contains("done by"), "{}", text(&o.stderr));
    assert_eq!(state(&data, 1), "canceled");
    assert!(control_dir_is_empty(&data));
}

/// Resumed from another folder, a download still goes where it was first meant to; `--out` moves it.
#[test]
fn a_resumed_download_keeps_its_folder() {
    let dir = scratch("folder");
    let (data, out, elsewhere, moved) = (dir.0.join("data"), dir.0.join("out"), dir.0.join("elsewhere"), dir.0.join("moved"));
    std::fs::create_dir_all(&elsewhere).unwrap();
    let count = |d: &Path| std::fs::read_dir(d).map_or(0, |d| d.count());
    let slow = Arc::new(AtomicBool::new(true));
    let url = server(slow.clone());
    for (id, to, extra) in [(1, &out, vec![]), (2, &moved, vec!["--out", moved.to_str().unwrap()])] {
        slow.store(true, Ordering::Relaxed);
        let mut get = Kill(Command::new(BIN).args(["get", &url, "--no-ffmpeg", "--data"]).arg(&data).arg("--out").arg(&out).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap());
        wait_for("running", || state(&data, id) == "running");
        assert_eq!(cli(&data, &["pause", &id.to_string()]).status.code(), Some(0));
        get.0.wait().unwrap();
        slow.store(false, Ordering::Relaxed);
        let before = count(to);
        let o = Command::new(BIN).args(["resume", &id.to_string(), "--no-ffmpeg", "--data"]).arg(&data).args(extra).current_dir(&elsewhere).stdin(Stdio::null()).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        assert_eq!((count(to) - before, count(&elsewhere)), (1, 0), "{}", text(&o.stdout));
    }
}

#[test]
fn an_unknown_option_is_refused_before_anything_is_queued() {
    let d = scratch("unknown");
    let o = Command::new(BIN).args(["-o", "x", "http://127.0.0.1:9/a.bin", "--data"]).arg(&d.0).output().unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("unknown option -o"));
    assert!(!d.0.join("jobs.log").exists() && !d.0.join("jobs.json").exists());
}
