//! `download serve` is a trust boundary: these run the real binary on 127.0.0.1 with scratch folders
//! and send it good and bad requests over a socket. No internet is used.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_download");

struct Server {
    child: Child,
    addr: String,
    token: Option<String>,
    data: PathBuf,
    out: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A scratch folder, removed when the test ends (declare it before the servers that use it).
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> Scratch {
    let d = std::env::temp_dir().join(format!("dl-serve-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("out")).unwrap();
    Scratch(d)
}

fn start(dir: &Scratch, extra: &[&str]) -> Server {
    let (data, out) = (dir.0.join("data"), dir.0.join("out"));
    let mut child = Command::new(BIN)
        .args(["serve", "--listen", "127.0.0.1:0", "--no-ffmpeg", "--jobs", "1", "--data"])
        .arg(&data)
        .arg("--out")
        .arg(&out)
        .args(extra)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut token = None;
    let addr = loop {
        let line = lines.next().expect("serve exited before listening").unwrap();
        if let Some(t) = line.strip_prefix("token ") {
            token = Some(t.to_string());
        } else if let Some(u) = line.strip_prefix("listening http://") {
            break u.to_string();
        }
    };
    // Keep reading stdout so saved-file lines never block the server.
    std::thread::spawn(move || lines.for_each(drop));
    Server { child, addr, token, data, out }
}

/// Send raw bytes, return the status code and the JSON body.
fn raw(addr: &str, request: &[u8]) -> (u16, serde_json::Value) {
    let mut s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let _ = s.write_all(request);
    let mut resp = Vec::new();
    let _ = s.read_to_end(&mut resp);
    let text = String::from_utf8_lossy(&resp);
    let code = text.split(' ').nth(1).and_then(|c| c.parse().ok()).unwrap_or_else(|| panic!("no status in {text:?}"));
    let body = text.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
    (code, serde_json::from_str(body).unwrap_or(serde_json::Value::Null))
}

fn post(addr: &str, token: &str, body: &str) -> (u16, serde_json::Value) {
    raw(addr, format!("POST /v1/downloads HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()).as_bytes())
}

fn get(addr: &str, token: &str, path: &str) -> (u16, serde_json::Value) {
    raw(addr, format!("GET {path} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {token}\r\n\r\n").as_bytes())
}

#[test]
fn refuses_bad_requests() {
    let dir = scratch("bad");
    let s = start(&dir, &["--pair"]);
    let (a, t) = (s.addr.as_str(), s.token.clone().unwrap());
    assert_eq!(t.len(), 64);
    let body = r#"{"url":"https://example.com/v.mp4"}"#;

    // Authentication comes first, whatever the request is.
    assert_eq!(raw(a, b"GET /v1/downloads HTTP/1.1\r\nHost: x\r\n\r\n").0, 401, "no token");
    assert_eq!(get(a, &"0".repeat(64), "/v1/downloads").0, 401, "wrong token");
    assert_eq!(get(a, &t[..63], "/v1/downloads").0, 401, "truncated token");
    assert_eq!(raw(a, format!("GET /v1/downloads?token={t} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).0, 401, "token in the query");
    assert_eq!(raw(a, format!("GET /v1/downloads HTTP/1.1\r\nAuthorization: Basic {t}\r\n\r\n").as_bytes()).0, 401, "not Bearer");
    assert_eq!(post(a, "nope", body).0, 401);

    // A web page cannot use the server even with the token.
    let page = format!("GET /v1/downloads HTTP/1.1\r\nAuthorization: Bearer {t}\r\nOrigin: https://evil.example\r\n\r\n");
    assert_eq!(raw(a, page.as_bytes()).0, 403);

    // Sizes and framing.
    let big = format!("{{\"url\":\"https://example.com/{}\"}}", "a".repeat(70_000));
    assert_eq!(post(a, &t, &big).0, 413, "body over 64 KiB");
    let fat = format!("GET /v1/downloads HTTP/1.1\r\nAuthorization: Bearer {t}\r\nX-Pad: {}\r\n\r\n", "p".repeat(9000));
    assert_eq!(raw(a, fat.as_bytes()).0, 431, "headers over 8 KiB");
    let many: String = (0..40).map(|i| format!("X-{i}: 1\r\n")).collect();
    assert_eq!(raw(a, format!("GET /v1/downloads HTTP/1.1\r\n{many}\r\n").as_bytes()).0, 431, "too many headers");
    let chunked = format!("POST /v1/downloads HTTP/1.1\r\nAuthorization: Bearer {t}\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n");
    assert_eq!(raw(a, chunked.as_bytes()).0, 400, "chunked");
    let no_len = format!("POST /v1/downloads HTTP/1.1\r\nAuthorization: Bearer {t}\r\nContent-Type: application/json\r\n\r\n{body}");
    assert_eq!(raw(a, no_len.as_bytes()).0, 411);
    let two_len = format!("POST /v1/downloads HTTP/1.1\r\nAuthorization: Bearer {t}\r\nContent-Length: 3\r\nContent-Length: 3\r\n\r\n{{}}x");
    assert_eq!(raw(a, two_len.as_bytes()).0, 400);
    let form = format!("POST /v1/downloads HTTP/1.1\r\nAuthorization: Bearer {t}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 5\r\n\r\nurl=x");
    assert_eq!(raw(a, form.as_bytes()).0, 415);
    assert_eq!(raw(a, b"NOT HTTP AT ALL\r\n\r\n").0, 400);

    // Only one link and typed options: no flags, paths or extra fields.
    for bad in [
        r#"{"url":"file:///etc/passwd"}"#,
        r#"{"url":"javascript:alert(1)"}"#,
        r#"{"url":"--exec=rm -rf ~"}"#,
        r#"{"url":"https://a.example/x https://b.example/y"}"#,
        r#"{"url":"https://example.com/v.mp4","args":["--exec","id"]}"#,
        r#"{"url":"https://example.com/v.mp4","out":"/tmp"}"#,
        r#"{"url":"https://example.com/v.mp4","mode":"shell"}"#,
        r#"{"url":"https://example.com/v.mp4","max_height":99999}"#,
        r#"{"url":"https://example.com/v.mp4","max_height":"tall"}"#,
        r#"{"url":42}"#,
        r#"{"link":"https://example.com/v.mp4"}"#,
        r#"["https://example.com/v.mp4"]"#,
        "not json",
    ] {
        let (code, v) = post(a, &t, bad);
        assert_eq!(code, 400, "{bad}: {v}");
        assert!(v["error"].is_string(), "{bad}: {v}");
    }

    // Routing.
    assert_eq!(get(a, &t, "/v1/downloads/999").0, 404);
    assert_eq!(get(a, &t, "/v1/downloads/../../etc/passwd").0, 404);
    assert_eq!(get(a, &t, "/").0, 404);
    assert_eq!(raw(a, format!("DELETE /v1/downloads/1 HTTP/1.1\r\nAuthorization: Bearer {t}\r\n\r\n").as_bytes()).0, 405);

    // A client that stalls mid-request is dropped, and the next one is served.
    let start = Instant::now();
    let mut slow = TcpStream::connect(a).unwrap();
    slow.write_all(b"GET /v1/downloads HTTP/1.1\r\nAuthor").unwrap();
    let (code, _) = get(a, &t, "/v1/downloads");
    assert_eq!(code, 200);
    assert!(start.elapsed() < Duration::from_secs(8), "stalled client held the server for {:?}", start.elapsed());
    drop(slow);

    // Nothing above was queued.
    assert_eq!(get(a, &t, "/v1/downloads").1["jobs"], serde_json::json!([]));
}

/// Serves `/doc.pdf` from 127.0.0.1.
fn file_server() -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let mut r = BufReader::new(c.try_clone().unwrap());
            while { let mut h = String::new(); r.read_line(&mut h).unwrap_or(0) > 2 } {}
            let body = b"%PDF-1.4\n% stash test file\n%%EOF\n";
            let _ = write!(&c, "HTTP/1.1 200 OK\r\nContent-Type: application/pdf\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = (&c).write_all(body);
        }
    });
    format!("http://{addr}/doc.pdf")
}

#[test]
fn queues_a_link_and_reports_status_without_local_paths() {
    let dir = scratch("ok");
    let s = start(&dir, &["--pair"]);
    let (a, t) = (s.addr.as_str(), s.token.clone().unwrap());
    let url = file_server();
    let (code, v) = post(a, &t, &format!(r#"{{"url":"{url}","mode":"video","max_height":"720p","subtitles":false}}"#));
    assert_eq!(code, 201, "{v}");
    let id = v["job"]["id"].as_u64().unwrap();
    assert_eq!(v["job"]["options"]["max_height"], 720);
    let deadline = Instant::now() + Duration::from_secs(20);
    let job = loop {
        let (code, v) = get(a, &t, &format!("/v1/downloads/{id}"));
        assert_eq!(code, 200);
        if v["job"]["state"] == "done" || v["job"]["state"] == "failed" || Instant::now() > deadline {
            break v["job"].clone();
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!(job["files"], serde_json::json!(["doc.pdf"]), "file names only: {job}");
    assert!(!job.to_string().contains(&*s.out.to_string_lossy()), "no local paths: {job}");
    assert_eq!(std::fs::read(s.out.join("doc.pdf")).unwrap(), b"%PDF-1.4\n% stash test file\n%%EOF\n");
    assert_eq!(get(a, &t, "/v1/downloads").1["jobs"][0]["id"], id);

    // The data folder belongs to serve: other writers wait their turn, queue controls are passed to
    // serve (tests/control.rs), read-only views still work.
    let data = s.data.to_string_lossy().to_string();
    let busy = Command::new(BIN).args(["prefs", "audio", "--data", &data]).output().unwrap();
    assert_eq!(busy.status.code(), Some(75), "{}", String::from_utf8_lossy(&busy.stderr));
    let done = Command::new(BIN).args(["pause", &id.to_string(), "--data", &data]).output().unwrap();
    assert_eq!(done.status.code(), Some(1), "a saved download cannot be paused");
    assert!(String::from_utf8_lossy(&done.stderr).contains("cannot pause a job that is done"), "{}", String::from_utf8_lossy(&done.stderr));
    let q = Command::new(BIN).args(["history", "--json", "--data", &data]).output().unwrap();
    assert!(q.status.success());
    let h: serde_json::Value = serde_json::from_slice(&q.stdout).unwrap();
    assert_eq!(h["jobs"][0]["state"], "done");
}

#[test]
fn token_is_shown_once_stored_hashed_and_rotated_by_pair() {
    let dir = scratch("token");
    let first = start(&dir, &[]);
    let old = first.token.clone().expect("a first start pairs");
    let stored = std::fs::read_to_string(first.data.join("serve-token")).unwrap();
    assert!(!stored.contains(&old), "the token itself is not stored");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(first.data.join("serve-token")).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    drop(first);

    let again = start(&dir, &[]);
    assert!(again.token.is_none(), "not shown a second time");
    assert_eq!(get(&again.addr, &old, "/v1/downloads").0, 200);
    drop(again);

    let rotated = start(&dir, &["--pair"]);
    let new = rotated.token.clone().unwrap();
    assert_ne!(new, old);
    assert_eq!(get(&rotated.addr, &old, "/v1/downloads").0, 401, "the old token stops working");
    assert_eq!(get(&rotated.addr, &new, "/v1/downloads").0, 200);
}

#[test]
fn never_listens_on_every_interface() {
    let dir = scratch("any");
    for any in ["0.0.0.0", "[::]:8765"] {
        let o = Command::new(BIN).args(["serve", "--listen", any, "--data"]).arg(dir.0.join("data")).output().unwrap();
        assert_eq!(o.status.code(), Some(2), "{any}");
        assert!(String::from_utf8_lossy(&o.stderr).contains("every interface"));
    }
}

fn req(
    s: &Server,
    method: &str,
    path: &str,
    extra_headers: &str,
    body: &str,
) -> (u16, serde_json::Value) {
    let t = s.token.as_deref().unwrap();
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {t}\r\n{extra_headers}Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        s.addr,
        body.len()
    );
    raw(&s.addr, head.as_bytes())
}

#[test]
fn web_app_extension_and_api() {
    let dir = scratch("webapi");
    let web = dir.0.join("web");
    std::fs::create_dir_all(&web).unwrap();
    std::fs::write(
        web.join("index.html"),
        "<!doctype html><title>stash</title>",
    )
    .unwrap();
    std::fs::write(web.join("app.js"), "1").unwrap();
    std::fs::create_dir_all(dir.0.join("out/YouTube")).unwrap();
    std::fs::write(dir.0.join("out/YouTube/clip.mp4"), b"0123456789").unwrap();
    let web_arg = web.to_string_lossy().into_owned();
    let s = start(&dir, &["--web", &web_arg]);
    let host = s.addr.clone();

    // Static files need no token and are served to any caller; unknown app routes get index.html.
    let get = |path: &str, headers: &str| {
        let mut c = TcpStream::connect(&s.addr).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        write!(c, "GET {path} HTTP/1.1\r\nHost: {host}\r\n{headers}\r\n").unwrap();
        let mut r = Vec::new();
        let _ = c.read_to_end(&mut r);
        String::from_utf8_lossy(&r).into_owned()
    };
    let page = get("/", "Sec-Fetch-Site: none\r\nSec-Fetch-Mode: navigate\r\n");
    assert!(
        page.starts_with("HTTP/1.1 200")
            && page.contains("<title>stash</title>")
            && page.contains("Content-Security-Policy"),
        "{page}"
    );
    assert!(get("/vault", "").contains("<title>stash</title>"));
    assert!(get("/app.js", "").contains("text/javascript"));
    assert!(get("/../serve-token", "").starts_with("HTTP/1.1 404"));

    // The same origin, an extension and native callers get in with the token; other pages do not.
    let same = format!("Origin: http://{host}\r\n");
    assert_eq!(req(&s, "GET", "/v1/info", &same, "").0, 200);
    assert_eq!(
        req(
            &s,
            "GET",
            "/v1/info",
            "Origin: chrome-extension://abcdefghijklmnop\r\n",
            ""
        )
        .0,
        200
    );
    assert_eq!(
        req(
            &s,
            "GET",
            "/v1/info",
            "Origin: moz-extension://1234-5678\r\n",
            ""
        )
        .0,
        200
    );
    assert_eq!(
        req(&s, "GET", "/v1/info", "Sec-Fetch-Site: same-origin\r\n", "").0,
        200
    );
    assert_eq!(
        req(
            &s,
            "GET",
            "/v1/info",
            "Origin: https://evil.example\r\n",
            ""
        )
        .0,
        403
    );
    assert_eq!(
        req(&s, "GET", "/v1/info", "Sec-Fetch-Site: cross-site\r\n", "").0,
        403
    );
    // An extension's GET in Chromium: no Origin, and no page behind it.
    let extension = "Sec-Fetch-Site: none\r\nSec-Fetch-Mode: cors\r\n";
    assert_eq!(req(&s, "GET", "/v1/info", extension, "").0, 200);
    let no_token = format!("GET /v1/info HTTP/1.1\r\nHost: {host}\r\n{extension}\r\n");
    assert_eq!(raw(&s.addr, no_token.as_bytes()).0, 401);
    // A rebound name pointing here is not the same origin.
    let rebound = format!(
        "GET /v1/info HTTP/1.1\r\nHost: evil.example:{}\r\nOrigin: http://evil.example:{}\r\nAuthorization: Bearer {}\r\n\r\n",
        s.addr.rsplit(':').next().unwrap(),
        s.addr.rsplit(':').next().unwrap(),
        s.token.as_deref().unwrap()
    );
    assert_eq!(raw(&s.addr, rebound.as_bytes()).0, 403);
    assert_eq!(
        raw(
            &s.addr,
            format!("GET /v1/info HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\n\r\n")
                .as_bytes()
        )
        .0,
        401
    );

    // Folders and routing.
    let (code, v) = req(
        &s,
        "POST",
        "/v1/folders",
        "",
        r#"{"name":"YouTube","colour":"poster-2"}"#,
    );
    assert_eq!(code, 201, "{v}");
    let yt = v["id"].as_u64().unwrap();
    assert_eq!(v["tree"]["folders"][0]["rule"]["host"], "youtube.com");
    assert_eq!(
        req(
            &s,
            "POST",
            "/v1/folders",
            "",
            r#"{"name":"YT","rule":{"kind":"set","site":"youtu.be"}}"#
        )
        .0,
        400
    );
    let (code, v) = req(
        &s,
        "POST",
        &format!("/v1/folders/{yt}"),
        "",
        r#"{"rule":{"kind":"set","type":"audio"}}"#,
    );
    assert_eq!(code, 200, "{v}");
    assert_eq!(
        req(
            &s,
            "POST",
            "/v1/folders",
            "",
            r#"{"name":"x","colour":"red;drop"}"#
        )
        .0,
        400
    );

    // Vault listing: folder rules shown, paths stay inside --out.
    let (code, v) = req(&s, "GET", "/v1/vault", "", "");
    assert_eq!(code, 200, "{v}");
    assert_eq!(v["folders"][0]["name"], "YouTube");
    assert_eq!(v["folders"][0]["rule"]["type"], "audio");
    let (_, v) = req(&s, "GET", "/v1/vault?path=YouTube", "", "");
    assert_eq!(v["files"][0]["type"], "video");
    assert_eq!(v["files"][0]["path"], "YouTube/clip.mp4");
    assert_eq!(req(&s, "GET", "/v1/vault?path=..%2F..", "", "").0, 400);
    assert_eq!(
        req(
            &s,
            "GET",
            "/v1/vault/file?path=..%2Fdata%2Fserve-token",
            "",
            ""
        )
        .0,
        404
    );
    let file = {
        let mut c = TcpStream::connect(&s.addr).unwrap();
        write!(c, "GET /v1/vault/file?path=YouTube%2Fclip.mp4 HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {}\r\n\r\n", s.token.as_deref().unwrap()).unwrap();
        let mut r = Vec::new();
        let _ = c.read_to_end(&mut r);
        String::from_utf8_lossy(&r).into_owned()
    };
    assert!(
        file.contains("attachment; filename=\"clip.mp4\"") && file.ends_with("0123456789"),
        "{file}"
    );

    // Queue controls and the change feed (the link is never fetched: the job is paused first).
    let (code, v) = req(
        &s,
        "POST",
        "/v1/downloads",
        "",
        r#"{"url":"http://127.0.0.1:9/never","mode":"audio"}"#,
    );
    assert_eq!(code, 201, "{v}");
    let id = v["job"]["id"].as_u64().unwrap();
    let (_, c0) = req(&s, "GET", "/v1/changes?since=0", "", "");
    assert!(c0["full"].as_bool().unwrap());
    let rev = c0["rev"].as_u64().unwrap();
    let (code, v) = req(&s, "POST", &format!("/v1/downloads/{id}/cancel"), "", "");
    assert_eq!(code, 200, "{v}");
    assert_eq!(v["job"]["state"], "canceled");
    let t0 = Instant::now();
    let (_, c1) = req(
        &s,
        "GET",
        &format!("/v1/changes?since={rev}&wait=3000"),
        "",
        "",
    );
    assert!(
        c1["rev"].as_u64().unwrap() > rev && t0.elapsed() < Duration::from_secs(3),
        "{c1}"
    );
    assert_eq!(
        req(&s, "POST", &format!("/v1/downloads/{id}/jump"), "", "").0,
        404
    );
    assert_eq!(
        req(&s, "POST", &format!("/v1/downloads/{id}/remove"), "", "").1["removed"],
        id
    );
    assert_eq!(req(&s, "POST", "/v1/downloads/999/now", "", "").0, 404);
    let (code, v) = req(
        &s,
        "POST",
        "/v1/prefs",
        "",
        r#"{"mode":"audio","max_height":720}"#,
    );
    assert_eq!(code, 200, "{v}");
    assert_eq!(req(&s, "GET", "/v1/prefs", "", "").1["mode"], "audio");
    assert_eq!(
        req(&s, "DELETE", &format!("/v1/folders/{yt}"), "", "").0,
        200
    );
    assert_eq!(
        req(&s, "GET", "/v1/folders", "", "").1["folders"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}
