//! `download serve`: take links from a phone (an iOS Shortcut) over HTTP and download them here.
//!
//! This is a trust boundary. It listens on 127.0.0.1 unless told one specific address, never on every
//! interface. Every request needs the pairing token, which is shown once and stored only as a SHA-256
//! hash. A request carries one http(s) link plus typed options; nothing from the network becomes a
//! flag, a path or a file read. Requests are small and slow ones are dropped. Responses carry file
//! names, never local paths.
//!
//!   POST /v1/downloads        {"url": "...", "mode": "video"|"audio", "max_height": 720, "subtitles": bool,
//!                             "compat": bool, "playlist": bool}   -> 201 {"job": {...}}
//!   GET  /v1/downloads        -> 200 {"jobs": [...]} newest 20
//!   GET  /v1/downloads/<id>   -> 200 {"job": {...}}
//!
//! Errors are `{"error": "..."}` with 400, 401, 403, 404, 405, 408, 411, 413, 415, 429 or 431.

use crate::ui::Level;
use crate::{Ctx, INTERRUPTED, Runner, answer_requests, catch_interrupt, die, open, view};
use download_engine::{Engine, Kind, Mode, Options, State};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const DEFAULT_PORT: u16 = 8765;
const MAX_HEAD: usize = 8 * 1024;
const MAX_BODY: usize = 4 * 1024;
const MAX_URL: usize = 2048;
/// A whole request must arrive within this, however slowly its bytes trickle in.
const DEADLINE: Duration = Duration::from_secs(5);
/// Jobs waiting or running before new links are refused.
const MAX_ACTIVE: usize = 200;

pub fn parse_listen(s: Option<&str>) -> Result<SocketAddr, String> {
    let addr = match s {
        None => SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), DEFAULT_PORT),
        Some(s) => s
            .parse::<SocketAddr>()
            .or_else(|_| s.parse::<IpAddr>().map(|ip| SocketAddr::new(ip, DEFAULT_PORT)))
            .map_err(|_| format!("--listen needs an IP address, optionally with :PORT (got \"{s}\")"))?,
    };
    if addr.ip().is_unspecified() {
        return Err("refusing to listen on every interface (0.0.0.0 or ::). Pick one address: 127.0.0.1 (the default, for `tailscale serve`), or this machine's Tailscale or LAN address".into());
    }
    if network(addr.ip()) == Net::Public {
        return Err(format!("refusing to listen on {}, a public internet address. Use 127.0.0.1 with `tailscale serve` (docs/IOS-SHORTCUT.md), or a Tailscale or LAN address", addr.ip()));
    }
    Ok(addr)
}

#[derive(PartialEq, Debug)]
pub enum Net {
    Loopback,
    /// Tailscale's ranges (100.64.0.0/10, fd7a:115c:a1e0::/48): traffic is already encrypted by WireGuard.
    Tailscale,
    /// RFC 1918, link-local and IPv6 unique-local: plain HTTP here crosses the local network readable.
    Local,
    Public,
}

pub fn network(ip: IpAddr) -> Net {
    match ip {
        IpAddr::V4(v) if v.is_loopback() => Net::Loopback,
        IpAddr::V4(v) if v.octets()[0] == 100 && (64..128).contains(&v.octets()[1]) => Net::Tailscale,
        IpAddr::V4(v) if v.is_private() || v.is_link_local() => Net::Local,
        IpAddr::V6(v) if v.is_loopback() => Net::Loopback,
        IpAddr::V6(v) if v.to_ipv4_mapped().is_some() => network(IpAddr::V4(v.to_ipv4_mapped().unwrap())),
        IpAddr::V6(v) if v.segments()[..3] == Ipv6Addr::new(0xfd7a, 0x115c, 0xa1e0, 0, 0, 0, 0, 0).segments()[..3] => Net::Tailscale,
        IpAddr::V6(v) if (v.segments()[0] & 0xfe00) == 0xfc00 || (v.segments()[0] & 0xffc0) == 0xfe80 => Net::Local,
        _ => Net::Public,
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    s.len().is_multiple_of(2).then_some(())?;
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

fn sha256(b: &[u8]) -> Vec<u8> {
    aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, b).as_ref().to_vec()
}

/// The stored token hash, or a new token (returned once, for display) when there is none or `pair` asks.
fn token(data: &Path, pair: bool) -> Result<(Vec<u8>, Option<String>), String> {
    let file = data.join("serve-token");
    if !pair && let Some(d) = std::fs::read_to_string(&file).ok().and_then(|s| unhex(s.trim())).filter(|d| d.len() == 32) {
        return Ok((d, None));
    }
    let mut raw = [0u8; 32];
    aws_lc_rs::rand::fill(&mut raw).map_err(|_| "no system randomness for a token".to_string())?;
    let token = hex(&raw);
    let digest = sha256(token.as_bytes());
    let tmp = file.with_extension("tmp");
    let mut o = std::fs::File::options();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(&tmp).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    f.write_all(format!("{}\n", hex(&digest)).as_bytes()).and_then(|_| f.sync_all()).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &file).map_err(|e| format!("cannot write {}: {e}", file.display()))?;
    Ok((digest, Some(token)))
}

/// One link and typed options; anything else in the body is refused.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewDownload {
    url: String,
    mode: Option<Mode>,
    /// A number, or text such as "720", "720p" or "best": Shortcuts' number fields are not checked on a device.
    max_height: Option<Value>,
    subtitles: Option<bool>,
    compat: Option<bool>,
    playlist: Option<bool>,
}

fn height(v: &Value) -> Result<Option<u32>, String> {
    let bad = || format!("max_height must be a height in pixels such as 720, or \"best\" (got {v})");
    match v {
        Value::Null => Ok(None),
        Value::Number(n) => match (n.as_u64(), n.as_f64()) {
            (Some(h), _) => u32::try_from(h).map(Some).map_err(|_| bad()),
            (None, Some(f)) if f.fract() == 0.0 && (0.0..=u32::MAX as f64).contains(&f) => Ok(Some(f as u32)),
            _ => Err(bad()),
        },
        Value::String(s) if s.trim().eq_ignore_ascii_case("best") => Ok(None),
        Value::String(s) => s.trim().trim_end_matches(['p', 'P']).parse().map(Some).map_err(|_| bad()),
        _ => Err(bad()),
    }
}

/// The link, if it is a single http(s) URL.
fn link(url: &str) -> Result<&str, String> {
    if url.len() > MAX_URL {
        return Err(format!("the link is longer than {MAX_URL} characters"));
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("send one link, without spaces".into());
    }
    let u = url::Url::parse(url).map_err(|_| "not a link".to_string())?;
    if !matches!(u.scheme(), "http" | "https") || u.host_str().is_none_or(str::is_empty) {
        return Err("only http and https links are accepted".into());
    }
    Ok(url)
}

/// Validate a request body and queue its link.
fn submit(engine: &Engine, body: &[u8]) -> Result<Value, (u16, String)> {
    let req: NewDownload = serde_json::from_slice(body).map_err(|e| (400, format!("bad request body: {e}")))?;
    let url = link(&req.url).map_err(|e| (400, e))?;
    let prefs = engine.prefs();
    let opts = Options {
        mode: req.mode.unwrap_or(prefs.mode),
        max_height: match &req.max_height {
            Some(v) => height(v).map_err(|e| (400, e))?,
            None => prefs.max_height,
        },
        subtitles: req.subtitles.unwrap_or(prefs.subtitles),
        compat: req.compat.unwrap_or(prefs.compat),
        playlist: req.playlist.or(prefs.playlist),
    };
    opts.validate().map_err(|e| (400, e))?;
    // The link alone goes to the parser, so nothing in it can turn into options.
    let cmd = engine.preview(url, &opts).map_err(|e| (400, e))?;
    let [one] = cmd.urls.as_slice() else { return Err((400, "send exactly one link".into())) };
    let all = engine.jobs();
    if all.iter().filter(|j| matches!(j.state, State::Queued | State::Running | State::Paused | State::Downloaded)).count() >= MAX_ACTIVE {
        return Err((429, format!("the queue is full ({MAX_ACTIVE} waiting); try again later")));
    }
    let job = engine.submit(one, &opts).map_err(|e| (400, e))?.remove(0);
    Ok(view(&job, &[], false))
}

struct Head {
    method: String,
    path: String,
    auth: Option<String>,
    content_type: Option<String>,
    length: Option<usize>,
    chunked: bool,
    origin: bool,
}

fn wait(e: &std::io::Error) -> bool {
    matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut | std::io::ErrorKind::Interrupted)
}

/// Read and parse the request head; `buf` keeps any body bytes that came with it.
fn read_head(s: &mut TcpStream, buf: &mut Vec<u8>, deadline: Instant) -> Result<(Head, usize), (u16, String)> {
    let mut chunk = [0u8; 1024];
    loop {
        let mut headers = [httparse::EMPTY_HEADER; 32];
        let mut req = httparse::Request::new(&mut headers);
        match req.parse(buf) {
            Ok(httparse::Status::Complete(n)) if n <= MAX_HEAD => {
                let mut head = Head {
                    method: req.method.unwrap_or_default().to_string(),
                    path: req.path.unwrap_or_default().to_string(),
                    auth: None,
                    content_type: None,
                    length: None,
                    chunked: false,
                    origin: false,
                };
                for h in req.headers.iter() {
                    let value = std::str::from_utf8(h.value).map_err(|_| (400, "header is not UTF-8".to_string()))?.trim();
                    match h.name.to_ascii_lowercase().as_str() {
                        "authorization" => head.auth = Some(value.to_string()),
                        "content-type" => head.content_type = Some(value.to_ascii_lowercase()),
                        "content-length" => {
                            let n = value.parse().ok().filter(|_| value.bytes().all(|b| b.is_ascii_digit()));
                            if n.is_none() || head.length.is_some() {
                                return Err((400, "bad Content-Length".into()));
                            }
                            head.length = n;
                        }
                        "transfer-encoding" => head.chunked = true,
                        // Browsers send Origin, and Sec-Fetch-* even where they leave Origin out.
                        "origin" | "sec-fetch-site" | "sec-fetch-mode" => head.origin = true,
                        _ => {}
                    }
                }
                return Ok((head, n));
            }
            Ok(httparse::Status::Complete(_)) => return Err((431, "request headers are too large".into())),
            Ok(httparse::Status::Partial) if buf.len() >= MAX_HEAD => return Err((431, "request headers are too large".into())),
            Ok(httparse::Status::Partial) => {}
            Err(httparse::Error::TooManyHeaders) => return Err((431, "too many request headers".into())),
            Err(e) => return Err((400, format!("malformed request: {e}"))),
        }
        if Instant::now() >= deadline {
            return Err((408, "the request took too long".into()));
        }
        match s.read(&mut chunk) {
            Ok(0) => return Err((400, "connection closed mid-request".into())),
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) if wait(&e) => {}
            Err(e) => return Err((400, format!("read failed: {e}"))),
        }
    }
}

fn read_body(s: &mut TcpStream, buf: &mut Vec<u8>, start: usize, len: usize, deadline: Instant) -> Result<Vec<u8>, (u16, String)> {
    let mut chunk = [0u8; 1024];
    while buf.len() < start + len {
        if Instant::now() >= deadline {
            return Err((408, "the request took too long".into()));
        }
        match s.read(&mut chunk) {
            Ok(0) => return Err((400, "connection closed mid-body".into())),
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) if wait(&e) => {}
            Err(e) => return Err((400, format!("read failed: {e}"))),
        }
    }
    if buf.len() > start + len {
        return Err((400, "more bytes than Content-Length".into()));
    }
    Ok(buf[start..].to_vec())
}

fn authorized(head: &Head, digest: &[u8]) -> bool {
    let Some(token) = head.auth.as_deref().and_then(|a| a.strip_prefix("Bearer ")) else { return false };
    aws_lc_rs::constant_time::verify_slices_are_equal(&sha256(token.trim().as_bytes()), digest).is_ok()
}

/// Handle one request; returns the status, the JSON body and a short note for the log.
fn respond(s: &mut TcpStream, engine: &Engine, digest: &[u8]) -> (u16, Value, String) {
    let deadline = Instant::now() + DEADLINE;
    let mut buf = Vec::with_capacity(1024);
    let fail = |(code, msg): (u16, String)| (code, json!({ "error": msg }), msg);
    let (head, start) = match read_head(s, &mut buf, deadline) {
        Ok(h) => h,
        Err(e) => return fail(e),
    };
    let route = format!("{} {}", head.method, crate::ui::fit(head.path.split('?').next().unwrap_or(""), 48));
    let fail = |(code, msg): (u16, String)| (code, json!({ "error": msg }), format!("{route}  {msg}"));
    // Browsers send Origin; the Shortcut does not need to. A web page never gets to use the token.
    if head.origin {
        return fail((403, "requests from web pages are not accepted".into()));
    }
    if !authorized(&head, digest) {
        return fail((401, "missing or wrong token (Authorization: Bearer <token>)".into()));
    }
    if head.chunked {
        return fail((400, "send the body with Content-Length, not chunked".into()));
    }
    let path = head.path.split('?').next().unwrap_or("");
    let segments: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    match (head.method.as_str(), segments.as_slice()) {
        ("POST", ["", "v1", "downloads"]) => {
            if head.content_type.as_deref().is_some_and(|t| t.split(';').next().unwrap_or("").trim() != "application/json") {
                return fail((415, "send the body as JSON (Content-Type: application/json)".into()));
            }
            let Some(len) = head.length else { return fail((411, "Content-Length is required".into())) };
            if len > MAX_BODY {
                return fail((413, format!("the body is larger than {MAX_BODY} bytes")));
            }
            let body = match read_body(s, &mut buf, start, len, deadline) {
                Ok(b) => b,
                Err(e) => return fail(e),
            };
            match submit(engine, &body) {
                Ok(job) => {
                    let note = format!("{route}  queued #{} {}", job["id"], job["url"].as_str().unwrap_or(""));
                    (201, json!({ "job": job }), note)
                }
                Err(e) => fail(e),
            }
        }
        ("GET", ["", "v1", "downloads"]) => {
            let all = engine.jobs();
            let mut top: Vec<_> = all.iter().filter(|j| j.parent.is_none() && j.kind != Kind::Import).collect();
            top.sort_by_key(|j| std::cmp::Reverse(j.id));
            let v: Vec<Value> = top.iter().take(20).map(|j| view(j, &all, false)).collect();
            (200, json!({ "jobs": v }), route)
        }
        ("GET", ["", "v1", "downloads", id]) => {
            let all = engine.jobs();
            match id.parse::<u64>().ok().and_then(|id| all.iter().find(|j| j.id == id)) {
                Some(j) => (200, json!({ "job": view(j, &all, false) }), route),
                None => fail((404, "no such download".into())),
            }
        }
        (_, ["", "v1", "downloads"] | ["", "v1", "downloads", _]) => fail((405, "method not allowed".into())),
        _ => fail((404, "not found".into())),
    }
}

fn reply(s: &mut TcpStream, code: u16, body: &Value) {
    let reason = match code {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        411 => "Length Required",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        _ => "Error",
    };
    let body = body.to_string();
    let auth = if code == 401 { "WWW-Authenticate: Bearer\r\n" } else { "" };
    let _ = write!(
        s,
        "HTTP/1.1 {code} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n{auth}\r\n{body}",
        body.len()
    );
    // Let the client read the answer before the socket closes over any body it is still sending.
    let _ = s.shutdown(Shutdown::Write);
    let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
    let mut sink = [0u8; 4096];
    let mut drained = 0;
    while drained < 64 * 1024 {
        match s.read(&mut sink) {
            Ok(n) if n > 0 => drained += n,
            _ => break,
        }
    }
}

pub fn run(ctx: &Ctx, listen: Option<&str>, pair: bool, plain_http: bool) -> ! {
    let addr = parse_listen(listen).unwrap_or_else(|e| die(2, e));
    if network(addr.ip()) == Net::Local && !plain_http {
        die(
            2,
            format!(
                "{} is on your local network, where plain HTTP lets anyone on it read the token. Use Tailscale (docs/IOS-SHORTCUT.md), or add --plain-http if you accept that",
                addr.ip()
            ),
        );
    }
    let (_guard, engine) = open(ctx);
    let (digest, new) = token(&ctx.data, pair).unwrap_or_else(|e| die(1, e));
    let listener = TcpListener::bind(addr).unwrap_or_else(|e| die(1, format!("cannot listen on {addr}: {e}")));
    listener.set_nonblocking(true).unwrap_or_else(|e| die(1, e));
    let local = listener.local_addr().unwrap_or(addr);
    let ui = &ctx.ui;
    let out = std::fs::canonicalize(&ctx.out).unwrap_or_else(|_| ctx.out.clone());
    match &new {
        Some(t) if ui.json => ui.out(&json!({ "event": "paired", "token": t }).to_string()),
        Some(t) => {
            ui.out(&format!("token {t}"));
            eprintln!("{}", ui.dim("  shown once: put it in the Shortcut as the header  Authorization: Bearer <token>"));
            eprintln!("{}", ui.dim("  `download serve --pair` makes a new one and the old one stops working"));
        }
        None if !ui.json => eprintln!("{}", ui.dim("  paired earlier; `download serve --pair` makes a new token")),
        None => {}
    }
    if ui.json {
        ui.out(&json!({ "event": "listening", "url": format!("http://{local}"), "out": out }).to_string());
    } else {
        ui.out(&format!("listening http://{local}"));
        eprintln!("{}", ui.dim(&format!("  saving to {} · Ctrl-C stops", out.display())));
    }
    match network(local.ip()) {
        Net::Local => eprintln!("  plain HTTP on {}: the token crosses this network readable (--plain-http)", local.ip()),
        Net::Tailscale => eprintln!("{}", ui.dim(&format!("  {} looks like a Tailscale address: Tailscale encrypts traffic to it", local.ip()))),
        _ => {}
    }
    let runner = Runner { engine: &engine, ctx, failed: AtomicBool::new(false) };
    engine.ready().iter().for_each(|j| runner.finish(j.id));
    catch_interrupt();
    std::thread::scope(|s| {
        for _ in 0..ctx.jobs.max(1) {
            s.spawn(|| {
                while !INTERRUPTED.load(Ordering::Relaxed) {
                    match engine.run_next() {
                        Some(id) => runner.finish(id),
                        None => std::thread::sleep(Duration::from_millis(300)),
                    }
                }
            });
        }
        let mut drawn = Instant::now();
        let mut asked = Instant::now();
        loop {
            if INTERRUPTED.load(Ordering::Relaxed) {
                ui.note(Level::Info, "stopping: live recordings are kept, other downloads resume next time (Ctrl-C again quits now)");
                engine.stop_all();
                break;
            }
            match listener.accept() {
                Ok((mut stream, peer)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
                    let _ = stream.set_write_timeout(Some(DEADLINE));
                    let (code, body, note) = respond(&mut stream, &engine, &digest);
                    reply(&mut stream, code, &body);
                    let line = format!("{}  {code}  {note}", peer.ip());
                    ui.note(if code >= 400 { Level::Refused } else { Level::Info }, &line);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => ui.note(Level::Refused, &format!("accept failed: {e}")),
            }
            // Queue controls from other processes (`download pause 3` while this runs).
            if asked.elapsed() >= Duration::from_millis(200) {
                answer_requests(ctx, &engine, "serve");
                asked = Instant::now();
            }
            if drawn.elapsed() >= Duration::from_millis(150) {
                ui.tick(&engine.jobs());
                drawn = Instant::now();
            }
        }
    });
    ui.done();
    std::process::exit(130)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listens_on_one_address_only() {
        assert_eq!(parse_listen(None).unwrap().to_string(), "127.0.0.1:8765");
        assert_eq!(parse_listen(Some("100.64.1.2")).unwrap().to_string(), "100.64.1.2:8765");
        assert_eq!(parse_listen(Some("[::1]:9000")).unwrap().to_string(), "[::1]:9000");
        for any in ["0.0.0.0", "0.0.0.0:8765", "::", "[::]:8765"] {
            assert!(parse_listen(Some(any)).is_err(), "{any}");
        }
        assert!(parse_listen(Some("localhost")).is_err());
        for public in ["8.8.8.8", "203.0.113.9:80", "[2606:4700::1111]:8765", "100.128.0.1"] {
            assert!(parse_listen(Some(public)).unwrap_err().contains("public"), "{public}");
        }
    }

    #[test]
    fn sorts_addresses_by_network() {
        let n = |s: &str| network(s.parse().unwrap());
        assert_eq!(n("127.0.0.1"), Net::Loopback);
        assert_eq!(n("::1"), Net::Loopback);
        assert_eq!(n("100.64.0.1"), Net::Tailscale);
        assert_eq!(n("100.127.255.254"), Net::Tailscale);
        assert_eq!(n("fd7a:115c:a1e0::1"), Net::Tailscale);
        for local in ["10.0.0.2", "172.16.5.4", "192.168.1.20", "169.254.3.3", "fd12::1", "fe80::1", "::ffff:192.168.1.2"] {
            assert_eq!(n(local), Net::Local, "{local}");
        }
        for public in ["8.8.8.8", "100.63.0.1", "100.128.0.1", "2001:db8::1", "::ffff:8.8.8.8"] {
            assert_eq!(n(public), Net::Public, "{public}");
        }
    }

    #[test]
    fn only_single_web_links() {
        assert!(link("https://youtu.be/abc?t=1").is_ok());
        for bad in ["file:///etc/passwd", "javascript:alert(1)", "https://a.com/x https://b.com", "--exec rm", "ftp://h/x", "https://a.com/\nx", "http://", ""] {
            assert!(link(bad).is_err(), "{bad}");
        }
        assert!(link(&format!("https://a.com/{}", "x".repeat(MAX_URL))).is_err());
    }

    #[test]
    fn heights_from_numbers_and_text() {
        for (v, h) in [(json!(720), Some(720)), (json!(720.0), Some(720)), (json!("1080p"), Some(1080)), (json!("best"), None), (Value::Null, None)] {
            assert_eq!(height(&v).unwrap(), h, "{v}");
        }
        for bad in [json!(720.5), json!(-1), json!("tall"), json!(true), json!([720])] {
            assert!(height(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn token_hex_round_trip() {
        let b: Vec<u8> = (0..32).collect();
        assert_eq!(unhex(&hex(&b)).unwrap(), b);
        assert!(unhex("abc").is_none() && unhex("zz").is_none());
    }
}
