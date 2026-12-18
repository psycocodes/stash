use download_engine::{download, http::Http, model::{Format, Protocol}};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    path::PathBuf,
    sync::{atomic::AtomicBool, mpsc},
    thread,
    time::Duration,
};

struct TestDir(PathBuf);

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn resume(response: &'static str, replacement: Option<&[u8]>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let dir = TestDir(std::env::temp_dir().join(format!(
        "download-resume-{}-{}", std::process::id(), address.port()
    )));
    fs::create_dir(&dir.0).unwrap();
    let dest = dir.0.join("media.mp4");
    let origin = dir.0.join("media.mp4.origin");
    fs::write(&dest, b"abcde").unwrap();
    fs::write(&origin, "8\n\"original\"\n").unwrap();

    let (sent, received) = mpsc::channel();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let request: Vec<_> = BufReader::new(&stream).lines()
            .map(Result::unwrap).take_while(|line| !line.is_empty()).collect();
        stream.write_all(response.as_bytes()).unwrap();
        sent.send(request).unwrap();
    });
    let format = Format {
        id: "resume".into(), url: format!("http://{address}/media.mp4"),
        protocol: Protocol::Https, ext: "mp4".into(), vcodec: None, acodec: None,
        height: None, fps: None, bitrate: None, filesize: Some(8), language: None,
        preferred: true, animated_gif: false, headers: vec![],
    };
    let result = download::http(&Http::new(), &format, &dest, &AtomicBool::new(false), &mut |_, _| {});
    let request = received.recv_timeout(Duration::from_secs(5)).expect("no localhost request received");
    for (name, value) in [("if-range", "\"original\""), ("range", "bytes=5-7")] {
        assert!(request.iter().filter_map(|line| line.split_once(':'))
            .any(|(key, actual)| key.eq_ignore_ascii_case(name) && actual.trim() == value),
            "{name}: {request:?}");
    }
    if let Some(expected) = replacement {
        assert_eq!(result.unwrap(), expected.len() as u64);
        assert_eq!(fs::read(&dest).unwrap(), expected);
        assert!(!origin.exists());
    } else {
        assert!(result.is_err(), "{result:?}");
        assert_eq!(fs::read(&dest).unwrap(), b"abcde");
    }
}

#[test]
fn rejects_partial_response_with_wrong_start() {
    resume("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 4-7/8\r\nContent-Length: 4\r\nConnection: close\r\n\r\nwxyz", None);
}

#[test]
fn rejects_unsatisfied_range_with_shorter_total() {
    resume("HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */3\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", None);
}

#[test]
fn replaces_prefix_when_full_response_changes_size() {
    resume("HTTP/1.1 200 OK\r\nETag: \"changed\"\r\nContent-Length: 3\r\nConnection: close\r\n\r\nXYZ", Some(b"XYZ"));
}
