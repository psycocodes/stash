use download_engine::{Caps, Engine, Options, State};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

fn until(what: &str, f: impl Fn() -> bool) {
    let start = Instant::now();
    while !f() {
        assert!(start.elapsed() < Duration::from_secs(20), "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A server that trickles a file, so the job is still running when it is taken off the list.
#[test]
fn a_running_job_can_be_removed_at_once() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = server.local_addr().unwrap();
    std::thread::spawn(move || {
        for sock in server.incoming() {
            std::thread::spawn(move || {
                let mut sock = sock.unwrap();
                let _ = sock.read(&mut [0; 4096]);
                let _ = sock.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: 1000000\r\nConnection: close\r\n\r\n");
                while sock.write_all(&[7; 1000]).is_ok() {
                    std::thread::sleep(Duration::from_millis(20));
                }
            });
        }
    });
    let dir = std::env::temp_dir().join(format!("dl-remove-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let e = Engine::open(&dir, Caps::default()).unwrap();
    for before in ["", "cancel", "pause"] {
        let id = e.submit(&format!("http://{addr}/{before}clip.mp4"), &Options::default()).unwrap()[0].id;
        std::thread::scope(|s| {
            let worker = s.spawn(|| e.run_next());
            until("it starts", || e.jobs().iter().any(|j| j.state == State::Running && j.bytes > 0));
            if !before.is_empty() {
                e.control(id, before).unwrap();
            }
            e.control(id, "remove").unwrap();
            assert!(e.jobs().is_empty());
            assert_eq!(worker.join().unwrap(), Some(id), "the worker ends without a panic");
        });
        assert!(e.jobs().is_empty());
        let left = std::fs::read_dir(dir.join("work")).map(|d| d.count()).unwrap_or(0);
        assert_eq!(left, 0, "no work folder stays after {before:?} and remove");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
