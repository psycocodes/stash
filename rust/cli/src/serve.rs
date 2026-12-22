//! `stash serve`: take links from a phone (an iOS Shortcut) over HTTP and download them here.
//!
//! This is a trust boundary. It listens on 127.0.0.1 unless told one specific address, never on every
//! interface. Every request needs the pairing token, which is shown once and stored only as a SHA-256
//! hash. A request carries http(s) links plus typed options; nothing from the network becomes a
//! flag or a path outside --out. Requests are small and slow ones are dropped. Responses carry file
//! names, never local paths.
//!
//!   POST /v1/downloads        {"url": "..." or "text": "...", "mode": "video"|"audio", "max_height": 720,
//!                             "subtitles": bool, "compat": bool, "playlist": bool, "folder": "..."}
//!                             -> 201 {"job": {...}, "jobs": [...], "skipped": [{"url", "reason"}]}: `text` may hold
//!                             several links, each taken once; `job` is the first, null (and 200) if all were skipped
//!   POST /v1/links            {"text": "..."}  -> 200 {"links": [{"url", "site"}], "options"}: what it would queue
//!   GET  /v1/probe?url=<url>  -> 200 {"title", "site", "thumbnail", "duration", "kind", "count"}, read from the site;
//!                             422 {"error", "error_code"} when the site gives nothing
//!   GET  /v1/downloads        -> 200 {"jobs": [...]} newest 20
//!   GET  /v1/downloads/<id>   -> 200 {"job": {...}}
//!   POST /v1/downloads/<id>/<pause|resume|retry|cancel|remove|now|stop>  -> 200 {"job": {...}} or {"removed": id}
//!   GET  /v1/changes?since=<rev>&wait=<ms>  -> 200 {"rev", "full", "jobs", "removed"}: waits up to 25 s for a change
//!   GET  /v1/vault?path=<folder>   -> 200 the folders and files there (paths below --out only)
//!   GET  /v1/vault/file?path=<file> -> the file's bytes
//!   GET  /v1/thumb?path=<file> or ?job=<id>  -> a small picture, or 204 when there is none
//!   GET  /v1/folders  POST /v1/folders  POST|DELETE /v1/folders/<id>   the Vault folder rules
//!   POST /v1/folders/starter  -> 200 the tree, with the starter folders that were missing
//!   POST /v1/folders/restore  -> 200 the tree, with the last removed folder back
//!   GET  /v1/rules            -> 200 {"rules": [...]} in the order they win
//!   GET  /v1/route?url=<url>&type=<type>  -> 200 {"folder", "id", "rule"}: where a new download would go
//!   GET  /v1/prefs  POST /v1/prefs   GET /v1/info
//!
//! With `--web DIR` it also serves the stash web app from DIR at `/`. Browsers are let in only from that
//! same origin (on a loopback or literal-IP host, so a rebound domain name is not) and from browser
//! extensions; any other web page is refused. Every /v1 request still needs the token.
//!
//! Errors are `{"error": "..."}` with 400, 401, 403, 404, 405, 408, 411, 413, 415, 422, 429 or 431.

use crate::ui::{Level, bare, home};
use crate::style::{size_of, wrap};
use crate::{Ctx, INTERRUPTED, Runner, answer_requests, catch_interrupt, die, open, view};
use stash_engine::rules::MediaType;
use stash_engine::thumbs::{data_url, image_type};
use stash_engine::{Engine, ErrorCode, Kind, Mode, Options, State};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{IsTerminal, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const DEFAULT_PORT: u16 = 8765;
const MAX_HEAD: usize = 8 * 1024;
/// Room for a paste of a few hundred links.
const MAX_BODY: usize = 64 * 1024;
const MAX_URL: usize = 2048;
/// A whole request must arrive within this, however slowly its bytes trickle in.
const DEADLINE: Duration = Duration::from_secs(5);
/// Jobs waiting or running before new links are refused.
const MAX_ACTIVE: usize = 200;
/// Connections handled at once; more are answered 429 straight away.
const MAX_CONNECTIONS: usize = 32;
/// The longest a /v1/changes request waits for something to change.
const MAX_WAIT: Duration = Duration::from_secs(25);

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

/// One link, or a text with links in it, and typed options; anything else in the body is refused.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewDownload {
    url: Option<String>,
    text: Option<String>,
    /// Below the base folder; absent or empty lets the folder rules choose.
    folder: Option<String>,
    mode: Option<Mode>,
    /// A number, or text such as "720", "720p" or "best": Shortcuts' number fields are not checked on a device.
    max_height: Option<Value>,
    subtitles: Option<bool>,
    compat: Option<bool>,
    playlist: Option<bool>,
    /// A part of one video or audio, in seconds.
    start: Option<f64>,
    end: Option<f64>,
    /// When a live recording ends: after this many recorded seconds, or at this Unix time.
    stop_after: Option<u64>,
    stop_at: Option<u64>,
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

/// Validate a request body and queue its links.
fn submit(engine: &Engine, body: &[u8], out: &Path) -> Result<Value, (u16, String)> {
    let bad = |e: String| (400, e);
    let req: NewDownload = serde_json::from_slice(body).map_err(|e| (400, format!("bad request body: {e}")))?;
    let prefs = engine.prefs().timed(req.start, req.end, req.stop_after, req.stop_at);
    // A link's own words are never read as options; the words around links in a text are.
    let (text, base) = match (&req.url, &req.text) {
        (Some(url), None) => (link(url).map_err(bad)?, prefs),
        (None, Some(text)) => (text.as_str(), engine.preview(text, &prefs).map_err(bad)?.options),
        _ => return Err(bad("send either url or text".into())),
    };
    let opts = Options {
        mode: req.mode.unwrap_or(base.mode),
        max_height: match &req.max_height {
            Some(v) => height(v).map_err(bad)?,
            None => base.max_height,
        },
        subtitles: req.subtitles.unwrap_or(base.subtitles),
        compat: req.compat.unwrap_or(base.compat),
        playlist: req.playlist.or(base.playlist),
        ..base
    };
    // A playlist counts once, however long it is.
    let active = engine.jobs().iter().filter(|j| j.parent.is_none() && matches!(j.state, State::Queued | State::Running | State::Paused | State::Downloaded)).count();
    if active >= MAX_ACTIVE {
        return Err((429, format!("the queue is full ({MAX_ACTIVE} waiting); try again later")));
    }
    let done = engine.stash(text, &opts, req.folder.as_deref()).map_err(bad)?;
    engine.save_to(&done.jobs, out);
    let jobs: Vec<Value> = done.jobs.iter().map(|j| api_view(j, out)).collect();
    Ok(json!({ "job": jobs.first(), "jobs": jobs, "skipped": done.skipped }))
}

struct Head {
    method: String,
    path: String,
    auth: Option<String>,
    content_type: Option<String>,
    length: Option<usize>,
    chunked: bool,
    origin: bool,
    origin_value: Option<String>,
    fetch_site: Option<String>,
    host: Option<String>,
}

/// Who is calling, from the browser headers.
#[derive(Debug, PartialEq)]
enum Caller {
    /// No browser headers: the Shortcut, curl, the desktop app.
    Native,
    /// The web app served by this process (`--web`), from its own loopback or IP-literal origin.
    SameOrigin,
    /// A browser extension (chrome-extension://, moz-extension://).
    Extension,
    /// Any other web page: refused.
    Page,
}

/// The host part of a Host header, without the port; IPv6 keeps its brackets off.
fn host_name(host: &str) -> &str {
    if let Some(rest) = host.strip_prefix('[') {
        return rest.split(']').next().unwrap_or("");
    }
    host.rsplit_once(':')
        .filter(|(_, p)| p.bytes().all(|b| b.is_ascii_digit()))
        .map_or(host, |(h, _)| h)
}

/// A host a remote web page cannot point at this machine by DNS: an IP literal or `localhost`.
fn literal_host(host: &str) -> bool {
    let h = host_name(host);
    h.eq_ignore_ascii_case("localhost") || h.parse::<IpAddr>().is_ok()
}

fn caller(head: &Head, web: bool) -> Caller {
    if !head.origin {
        return Caller::Native;
    }
    if let Some(o) = &head.origin_value {
        let o = o.to_ascii_lowercase();
        if [
            "chrome-extension://",
            "moz-extension://",
            "safari-web-extension://",
        ]
        .iter()
        .any(|p| o.starts_with(p) && o.len() > p.len())
        {
            return Caller::Extension;
        }
    }
    // Chromium leaves Origin out of an extension's GET. `none` means no page asked for it, and a page cannot send that itself.
    if head.origin_value.is_none() && head.fetch_site.as_deref() == Some("none") {
        return Caller::Extension;
    }
    if web && let Some(host) = head.host.as_deref().filter(|h| literal_host(h)) {
        let same = match &head.origin_value {
            Some(o) => o.eq_ignore_ascii_case(&format!("http://{host}")),
            None => head.fetch_site.as_deref() == Some("same-origin"),
        };
        if same {
            return Caller::SameOrigin;
        }
    }
    Caller::Page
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
                    origin_value: None,
                    fetch_site: None,
                    host: None,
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
                        "origin" => {
                            head.origin = true;
                            head.origin_value = Some(value.to_string()).filter(|v| v != "null");
                        }
                        "sec-fetch-site" => {
                            head.origin = true;
                            head.fetch_site = Some(value.to_ascii_lowercase());
                        }
                        "sec-fetch-mode" => head.origin = true,
                        "host" => head.host = Some(value.to_string()),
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

/// What one request is answered with.
enum Out {
    Json(u16, Value),
    /// A file from the Vault, sent as an attachment.
    File(std::path::PathBuf),
    /// A file of the web app.
    Static(Vec<u8>, &'static str),
    /// A small picture made here, or none.
    Picture(Option<Vec<u8>>),
}

/// What `respond` needs besides the request.
struct Srv<'a> {
    engine: &'a Engine,
    digest: &'a [u8],
    /// The output (base) folder.
    out: &'a Path,
    /// The web app's folder (`--web`).
    web: Option<&'a Path>,
    ffmpeg: Option<&'a Path>,
}

fn query(path: &str, key: &str) -> Option<String> {
    let q = path.split_once('?')?.1;
    q.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        (k == key).then(|| percent_decode(v))
    })
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => match (
                char::from(b[i + 1]).to_digit(16),
                char::from(b[i + 2]).to_digit(16),
            ) {
                (Some(h), Some(l)) => {
                    out.push((h * 16 + l) as u8);
                    i += 2;
                }
                _ => out.push(b'%'),
            },
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A job as the API shows it: `view` plus its folder, "Do it now" and its saved files below --out.
fn api_view(j: &stash_engine::Job, out: &Path) -> Value {
    let mut v = view(j, false);
    v["folder"] = json!(j.folder);
    v["priority"] = json!(j.priority);
    let rel: Vec<String> = j
        .results
        .iter()
        .filter_map(|r| {
            Path::new(r)
                .strip_prefix(out)
                .ok()
                .map(|p| p.to_string_lossy().replace('\\', "/"))
        })
        .collect();
    v["paths"] = json!(rel);
    v
}

fn static_type(name: &str) -> &'static str {
    match name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "json" | "webmanifest" => "application/json",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// A file of the web app, by URL path; `/` and unknown app routes are `index.html`.
fn web_file(dir: &Path, path: &str) -> Option<(Vec<u8>, &'static str)> {
    let rel = stash_engine::vault::clean_rel(&percent_decode(path.trim_start_matches('/')))?;
    let file = if rel.is_empty() {
        dir.join("index.html")
    } else {
        dir.join(&rel)
    };
    match std::fs::read(&file) {
        Ok(b) => Some((b, static_type(&file.to_string_lossy()))),
        Err(_) if !rel.contains('.') => std::fs::read(dir.join("index.html"))
            .ok()
            .map(|b| (b, static_type("index.html"))),
        Err(_) => None,
    }
}

/// The bytes of a JSON body of at most MAX_BODY bytes.
fn json_bytes(
    s: &mut TcpStream,
    head: &Head,
    buf: &mut Vec<u8>,
    start: usize,
    deadline: Instant,
) -> Result<Vec<u8>, (u16, String)> {
    if head
        .content_type
        .as_deref()
        .is_some_and(|t| t.split(';').next().unwrap_or("").trim() != "application/json")
    {
        return Err((
            415,
            "send the body as JSON (Content-Type: application/json)".into(),
        ));
    }
    let Some(len) = head.length else {
        return Err((411, "Content-Length is required".into()));
    };
    if len > MAX_BODY {
        return Err((413, format!("the body is larger than {MAX_BODY} bytes")));
    }
    read_body(s, buf, start, len, deadline)
}

fn json_body(s: &mut TcpStream, head: &Head, buf: &mut Vec<u8>, start: usize, deadline: Instant) -> Result<Value, (u16, String)> {
    let body = json_bytes(s, head, buf, start, deadline)?;
    if body.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_slice(&body).map_err(|e| (400, format!("bad request body: {e}")))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FolderEdit {
    name: Option<String>,
    /// Parent folder id; `null` or absent is the base folder (for a new folder).
    parent: Option<u64>,
    rule: Option<stash_engine::rules::RuleChoice>,
    colour: Option<String>,
    /// Move under another folder (edit only); 0 is the base folder.
    #[serde(rename = "move")]
    move_to: Option<u64>,
    /// "Take it from [folder]": install the rule here and clear it there.
    #[serde(default)]
    take: bool,
}

fn colour(c: Option<String>) -> Result<Option<String>, (u16, String)> {
    match c {
        Some(c) if c.is_empty() => Ok(None),
        Some(c)
            if c.len() <= 32
                && c.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'#') =>
        {
            Ok(Some(c))
        }
        Some(_) => Err((400, "colour must be a palette name such as poster-3".into())),
        None => Ok(None),
    }
}

/// The terminal's log line for a request: what happened, and the detail. `None` for plain reads.
fn log_line(out: &Out, note: &str) -> Option<(String, String, bool)> {
    let Out::Json(code, body) = out else { return None };
    match *code {
        401 => Some(("refused".into(), "wrong token".into(), true)),
        400.. => Some(("refused".into(), body["error"].as_str().unwrap_or_default().to_string(), true)),
        _ if body.get("skipped").is_some() => {
            let n = body["jobs"].as_array().map_or(0, Vec::len);
            let skipped = body["skipped"].as_array().map_or(0, Vec::len);
            let link = body["job"]["url"].as_str().or(body["skipped"][0]["url"].as_str());
            let mut link = bare(link.unwrap_or("")).to_string();
            if skipped > 0 {
                link = format!("{skipped} skipped, {link}");
            }
            Some((format!("stashed {n}"), link, false))
        }
        _ if note.starts_with("GET ") => None,
        _ => Some(("changed".into(), note.split_once(' ').map_or(note, |(_, path)| path).to_string(), false)),
    }
}

/// Handle one request; returns the answer and a short note for the log. `who` is set to what called.
fn respond(s: &mut TcpStream, srv: &Srv, who: &mut &'static str) -> (Out, String) {
    let deadline = Instant::now() + DEADLINE;
    let mut buf = Vec::with_capacity(1024);
    let fail = |(code, msg): (u16, String)| (Out::Json(code, json!({ "error": msg })), msg);
    let (head, start) = match read_head(s, &mut buf, deadline) {
        Ok(h) => h,
        Err(e) => return fail(e),
    };
    let path = head.path.split('?').next().unwrap_or("").to_string();
    let route = format!("{} {}", head.method, crate::style::fit(&path, 48));
    let fail = |(code, msg): (u16, String)| {
        (
            Out::Json(code, json!({ "error": msg })),
            format!("{route}  {msg}"),
        )
    };
    // The web app's own files are not secret: no token, any caller.
    if let Some(dir) = srv.web
        && head.method == "GET"
        && !path.starts_with("/v1/")
        && path != "/v1"
    {
        return match web_file(dir, &path) {
            Some((b, t)) => (Out::Static(b, t), route),
            None => fail((404, "not found".into())),
        };
    }
    // Browsers send Origin; the Shortcut does not need to. Only the web app served here and browser
    // extensions may call the API from a browser, and they too need the token.
    let from = caller(&head, srv.web.is_some());
    *who = if from == Caller::Native { "phone" } else { "browser" };
    if from == Caller::Page {
        return fail((403, "requests from web pages are not accepted".into()));
    }
    if !authorized(&head, srv.digest) {
        return fail((
            401,
            "missing or wrong token (Authorization: Bearer <token>)".into(),
        ));
    }
    if head.chunked {
        return fail((400, "send the body with Content-Length, not chunked".into()));
    }
    let engine = srv.engine;
    let ok = |v: Value| (Out::Json(200, v), route.clone());
    let segments: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    match (head.method.as_str(), segments.as_slice()) {
        ("POST", ["", "v1", "downloads"]) => {
            let body = match json_bytes(s, &head, &mut buf, start, deadline) {
                Ok(b) => b,
                Err(e) => return fail(e),
            };
            match submit(engine, &body, srv.out) {
                Ok(done) => {
                    let queued: Vec<String> = done["jobs"].as_array().into_iter().flatten().map(|j| format!("#{} {}", j["id"], j["url"].as_str().unwrap_or(""))).collect();
                    let skipped = done["skipped"].as_array().map_or(0, Vec::len);
                    let skipped = if skipped > 0 { format!("  skipped {skipped}") } else { String::new() };
                    let note = format!("{route}  queued {}{skipped}", if queued.is_empty() { "nothing".into() } else { queued.join(", ") });
                    (Out::Json(if queued.is_empty() { 200 } else { 201 }, done), note)
                }
                Err(e) => fail(e),
            }
        }
        ("POST", ["", "v1", "links"]) => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Text {
                text: String,
            }
            let r = json_bytes(s, &head, &mut buf, start, deadline)
                .and_then(|b| serde_json::from_slice::<Text>(&b).map_err(|e| (400, format!("bad request body: {e}"))))
                .and_then(|t| engine.links(&t.text).map_err(|e| (400, e)));
            match r {
                Ok(l) => ok(json!(l)),
                Err(e) => fail(e),
            }
        }
        ("GET", ["", "v1", "probe"]) => {
            let url = query(&head.path, "url").unwrap_or_default();
            if let Err(e) = link(&url) {
                return fail((400, e));
            }
            match engine.probe(&url) {
                Ok(mut p) => {
                    p.thumbnail = p.thumbnail.and_then(|u| engine.thumb_url(&u, srv.ffmpeg)).and_then(|b| data_url(&b));
                    ok(json!(p))
                }
                Err(e) => (Out::Json(422, json!({ "error": e, "error_code": ErrorCode::of(&e) })), format!("{route}  {e}")),
            }
        }
        ("GET", ["", "v1", "thumb"]) => {
            let file = |rel: String| Some(srv.out.join(stash_engine::vault::clean_rel(&rel).filter(|r| !r.is_empty())?));
            let picture = match query(&head.path, "job").and_then(|j| j.parse().ok()) {
                Some(id) => engine.thumb_job(id, srv.ffmpeg),
                None => query(&head.path, "path").and_then(file).and_then(|f| engine.thumb_file(&f, srv.ffmpeg)),
            };
            (Out::Picture(picture), route)
        }
        ("GET", ["", "v1", "rules"]) => ok(json!({ "rules": engine.rules() })),
        ("GET", ["", "v1", "route"]) => {
            let media = match query(&head.path, "type").filter(|t| !t.is_empty()) {
                None => None,
                Some(t) => match MediaType::parse(&t) {
                    Some(m) => Some(m),
                    None => return fail((400, format!("unknown type “{t}”"))),
                },
            };
            ok(json!(engine.place(&query(&head.path, "url").unwrap_or_default(), media)))
        }
        ("POST", ["", "v1", "folders", "starter"]) => match engine.edit_folders(|t| Ok(t.add_starter())) {
            Ok(_) => ok(json!(engine.folders())),
            Err(e) => fail((500, e)),
        },
        ("POST", ["", "v1", "folders", "restore"]) => match engine.edit_folders(|t| t.restore_last()) {
            Ok(()) => ok(json!(engine.folders())),
            Err(e) => fail((409, e)),
        },
        ("GET", ["", "v1", "downloads"]) => {
            let all = engine.jobs();
            let mut top: Vec<_> = all
                .iter()
                .filter(|j| j.parent.is_none() && j.kind != Kind::Import)
                .collect();
            top.sort_by_key(|j| std::cmp::Reverse(j.id));
            let v: Vec<Value> = top
                .iter()
                .take(20)
                .map(|j| api_view(j, srv.out))
                .collect();
            ok(json!({ "jobs": v }))
        }
        ("GET", ["", "v1", "downloads", id]) => {
            let all = engine.jobs();
            match id
                .parse::<u64>()
                .ok()
                .and_then(|id| all.iter().find(|j| j.id == id))
            {
                Some(j) => ok(json!({ "job": api_view(j, srv.out) })),
                None => fail((404, "no such download".into())),
            }
        }
        ("POST", ["", "v1", "downloads", id, action]) => {
            let Some(id) = id.parse::<u64>().ok() else {
                return fail((404, "no such download".into()));
            };
            if ![
                "pause", "resume", "retry", "cancel", "remove", "now", "stop",
            ]
            .contains(action)
            {
                return fail((404, "not found".into()));
            }
            match engine.control(id, action) {
                Ok(()) => {
                    let all = engine.jobs();
                    match all.iter().find(|j| j.id == id) {
                        Some(j) => ok(json!({ "job": api_view(j, srv.out) })),
                        None => ok(json!({ "removed": id })),
                    }
                }
                Err(e) if e == "No such job" => fail((404, "no such download".into())),
                Err(e) => fail((409, e)),
            }
        }
        ("GET", ["", "v1", "changes"]) => {
            let since = query(&head.path, "since")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let wait = query(&head.path, "wait")
                .and_then(|v| v.parse::<u64>().ok())
                .map_or(Duration::ZERO, Duration::from_millis)
                .min(MAX_WAIT);
            let c = engine.wait_changes(since, wait);
            let jobs: Vec<Value> = c
                .jobs
                .iter()
                .filter(|j| j.kind != Kind::Import)
                .map(|j| api_view(j, srv.out))
                .collect();
            ok(json!({ "rev": c.rev, "full": c.full, "jobs": jobs, "removed": c.removed }))
        }
        ("GET", ["", "v1", "vault"]) => {
            let rel = query(&head.path, "path").unwrap_or_default();
            match stash_engine::vault::list(srv.out, &rel, &engine.folders()) {
                Ok(l) => ok(json!(l)),
                Err(e) => fail((400, e)),
            }
        }
        ("GET", ["", "v1", "vault", "file"]) => {
            let rel = query(&head.path, "path").unwrap_or_default();
            match stash_engine::vault::clean_rel(&rel)
                .filter(|r| !r.is_empty())
                .map(|r| srv.out.join(r))
            {
                Some(f) if f.is_file() => (Out::File(f), route),
                _ => fail((404, "no such file".into())),
            }
        }
        ("GET", ["", "v1", "folders"]) => ok(json!(engine.folders())),
        ("POST", ["", "v1", "folders"]) => {
            let edit: FolderEdit =
                match json_body(s, &head, &mut buf, start, deadline).and_then(|v| {
                    serde_json::from_value(v).map_err(|e| (400, format!("bad request body: {e}")))
                }) {
                    Ok(e) => e,
                    Err(e) => return fail(e),
                };
            let colour = match colour(edit.colour) {
                Ok(c) => c,
                Err(e) => return fail(e),
            };
            let choice = edit
                .rule
                .unwrap_or(stash_engine::rules::RuleChoice::Auto);
            match engine.edit_folders(|t| {
                t.create(
                    edit.parent,
                    edit.name.as_deref().unwrap_or(""),
                    &choice,
                    colour,
                )
            }) {
                Ok(id) => (
                    Out::Json(201, json!({ "id": id, "tree": engine.folders() })),
                    route,
                ),
                Err(e) => fail((400, e)),
            }
        }
        ("POST", ["", "v1", "folders", id]) => {
            let Some(id) = id.parse::<u64>().ok() else {
                return fail((404, "no such folder".into()));
            };
            let edit: FolderEdit =
                match json_body(s, &head, &mut buf, start, deadline).and_then(|v| {
                    serde_json::from_value(v).map_err(|e| (400, format!("bad request body: {e}")))
                }) {
                    Ok(e) => e,
                    Err(e) => return fail(e),
                };
            let colour_set = edit.colour.is_some();
            let colour = match colour(edit.colour) {
                Ok(c) => c,
                Err(e) => return fail(e),
            };
            let r = engine.edit_folders(|t| {
                if let Some(n) = &edit.name {
                    t.rename(id, n)?;
                }
                if let Some(r) = &edit.rule {
                    if edit.take {
                        t.take_rule(id, r)?
                    } else {
                        t.set_rule(id, r)?
                    }
                }
                if colour_set {
                    t.set_colour(id, colour)?;
                }
                if let Some(m) = edit.move_to {
                    t.move_folder(id, (m != 0).then_some(m))?;
                }
                Ok(())
            });
            match r {
                Ok(()) => ok(json!(engine.folders())),
                Err(e) => fail((400, e)),
            }
        }
        ("DELETE", ["", "v1", "folders", id]) => {
            let Some(id) = id.parse::<u64>().ok() else {
                return fail((404, "no such folder".into()));
            };
            let keep = query(&head.path, "keep").is_none_or(|v| v != "0");
            match engine.edit_folders(|t| t.remove(id, keep)) {
                Ok(removed) => ok(json!({ "removed": removed, "tree": engine.folders() })),
                Err(e) => fail((400, e)),
            }
        }
        ("GET", ["", "v1", "prefs"]) => ok(json!(engine.prefs())),
        ("POST", ["", "v1", "prefs"]) => {
            let o: Options = match json_body(s, &head, &mut buf, start, deadline).and_then(|v| {
                serde_json::from_value(v).map_err(|e| (400, format!("bad request body: {e}")))
            }) {
                Ok(o) => o,
                Err(e) => return fail(e),
            };
            match engine.set_prefs(o) {
                Ok(()) => ok(json!(engine.prefs())),
                Err(e) => fail((400, e)),
            }
        }
        ("GET", ["", "v1", "info"]) => ok(json!({
            "app": "stash",
            "version": stash_engine::VERSION,
            "folder": srv.out.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        })),
        (
            _,
            [
                "",
                "v1",
                "downloads" | "links" | "probe" | "thumb" | "rules" | "route" | "changes" | "vault" | "folders" | "prefs" | "info",
                ..,
            ],
        ) if segments.len() <= 5 => fail((405, "method not allowed".into())),
        _ => fail((404, "not found".into())),
    }
}

fn reply_out(s: &mut TcpStream, out: Out) -> u16 {
    match out {
        Out::Json(code, body) => {
            reply(s, code, &body);
            code
        }
        Out::Static(bytes, ctype) => {
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; img-src 'self' blob: data:; media-src 'self' blob:; style-src 'self' 'unsafe-inline'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'\r\nConnection: close\r\n\r\n",
                bytes.len()
            );
            let _ = s.write_all(&bytes);
            let _ = s.shutdown(Shutdown::Write);
            200
        }
        Out::Picture(None) => {
            let _ = write!(s, "HTTP/1.1 204 No Content\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n");
            let _ = s.shutdown(Shutdown::Write);
            204
        }
        Out::Picture(Some(b)) => {
            let ctype = image_type(&b).unwrap_or("application/octet-stream");
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\nCache-Control: private, max-age=600\r\nConnection: close\r\n\r\n",
                b.len()
            );
            let _ = s.write_all(&b);
            let _ = s.shutdown(Shutdown::Write);
            200
        }
        Out::File(path) => match std::fs::File::open(&path) {
            Ok(mut f) => {
                let len = f.metadata().map(|m| m.len()).unwrap_or(0);
                let name: String = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
                    .chars()
                    .map(|c| {
                        if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' {
                            c
                        } else {
                            '_'
                        }
                    })
                    .collect();
                let ctype = static_type(&name);
                let ctype = if ctype.starts_with("text/html") || ctype.starts_with("image/svg") {
                    "application/octet-stream"
                } else {
                    ctype
                };
                let _ = s.set_write_timeout(None);
                let _ = write!(
                    s,
                    "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {len}\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
                );
                let _ = std::io::copy(&mut f, s);
                let _ = s.shutdown(Shutdown::Write);
                200
            }
            Err(_) => {
                reply(s, 404, &json!({ "error": "no such file" }));
                404
            }
        },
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
        409 => "Conflict",
        408 => "Request Timeout",
        411 => "Length Required",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        422 => "Unprocessable Content",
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

pub fn run(ctx: &Ctx, listen: Option<&str>, pair: bool, plain_http: bool, web: Option<&Path>) -> ! {
    let web = web.map(|w| {
        std::fs::canonicalize(w).unwrap_or_else(|e| die(2, format!("--web {}: {e}", w.display())))
    });
    if let Some(w) = &web
        && !w.join("index.html").is_file()
    {
        die(2, format!("--web {} has no index.html", w.display()));
    }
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
    // A person watching gets the guide's screen and log; anything piped gets the lines it always got.
    let pretty = !ui.json && ui.tty && std::io::stdout().is_terminal();
    ui.serve_log.store(pretty, Ordering::Relaxed);
    let width = size_of(2).0;
    let wrapped = |text: &str| -> Vec<String> { wrap(&ui.err.plain(text), width.saturating_sub(3)).into_iter().map(|l| format!("  {l}")).collect() };
    if ui.tty && !ui.json && width >= 36 {
        ui.say(&ui.err.logo(false));
    }
    match &new {
        Some(t) if ui.json => ui.out(&json!({ "event": "paired", "token": t }).to_string()),
        Some(t) if pretty => {
            ui.say(&wrapped("Token, shown once. Paste it in the phone, the browser or the extension:"));
            ui.say(&[String::new()]);
            ui.out(t);
            ui.say(&[String::new()]);
        }
        Some(t) => {
            ui.out(&format!("token {t}"));
            ui.say(&wrapped("shown once: put it in the Shortcut as the header  Authorization: Bearer <token>"));
            ui.say(&wrapped("`stash serve --pair` makes a new one and the old one stops working"));
        }
        None if !ui.json => ui.say(&wrapped("paired earlier; `stash serve --pair` makes a new token").iter().map(|l| ui.err.dim(l)).collect::<Vec<_>>()),
        None => {}
    }
    if ui.json {
        ui.out(&json!({ "event": "listening", "url": format!("http://{local}"), "out": out }).to_string());
    } else if pretty {
        let url = format!("http://{local}");
        // An address is for copying, so where it does not fit it moves down instead of being cut.
        let mut lines = if url.len() + 15 <= width { vec![format!("  listening   {url}")] } else { vec!["  listening".into(), format!("  {url}")] };
        lines.extend([
            format!("  saving to   {}", ui.err.fit_end(&home(&out.to_string_lossy()), width.saturating_sub(15))),
            "  Ctrl-C stops it".into(),
            String::new(),
        ]);
        ui.say(&lines);
    } else {
        ui.out(&format!("listening http://{local}"));
        ui.say(&[ui.err.dim(&format!("  saving to {} {} Ctrl-C stops", out.display(), ui.err.glyph("·", "-")))]);
    }
    match network(local.ip()) {
        Net::Local => ui.say(&wrapped(&format!("plain HTTP on {}: the token crosses this network readable (--plain-http)", local.ip()))),
        Net::Tailscale => ui.say(&wrapped(&format!("{} looks like a Tailscale address: Tailscale encrypts traffic to it", local.ip())).iter().map(|l| ui.err.dim(l)).collect::<Vec<_>>()),
        _ => {}
    }
    if web.is_some() && !ui.json {
        ui.say(&wrapped(&format!("stash web app: http://{local}/ (paste the token there once)")).iter().map(|l| ui.err.dim(l)).collect::<Vec<_>>());
    }
    let srv = Srv { engine: &engine, digest: &digest, out: &out, web: web.as_deref(), ffmpeg: ctx.ffmpeg.as_deref() };
    let active = std::sync::atomic::AtomicUsize::new(0);
    let runner = Runner { engine: &engine, ctx, failed: AtomicBool::new(false) };
    engine.ready().iter().for_each(|j| runner.finish(j.id));
    catch_interrupt();
    engine.set_slots(ctx.jobs);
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
                    if active.load(Ordering::Relaxed) >= MAX_CONNECTIONS {
                        reply(&mut stream, 429, &json!({ "error": "too many connections; try again" }));
                        continue;
                    }
                    active.fetch_add(1, Ordering::Relaxed);
                    let (srv, active) = (&srv, &active);
                    s.spawn(move || {
                        let mut who = "phone";
                        let (out, note) = respond(&mut stream, srv, &mut who);
                        let line = log_line(&out, &note);
                        let quiet = matches!(out, Out::Static(..) | Out::Picture(..)) || note.starts_with("GET /v1/changes");
                        let code = reply_out(&mut stream, out);
                        if pretty {
                            if let Some((what, detail, alert)) = line {
                                ui.log(who, &what, &detail, alert);
                            }
                        } else if code >= 400 || !quiet {
                            ui.note(if code >= 400 { Level::Refused } else { Level::Info }, &format!("{}  {code}  {note}", peer.ip()));
                        }
                        active.fetch_sub(1, Ordering::Relaxed);
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => ui.note(Level::Refused, &format!("accept failed: {e}")),
            }
            // Queue controls from other processes (`stash pause 3` while this runs).
            if asked.elapsed() >= Duration::from_millis(200) {
                answer_requests(ctx, &engine, "serve");
                asked = Instant::now();
            }
            if drawn.elapsed() >= Duration::from_millis(200) {
                ui.tick(|| engine.jobs());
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
    fn a_body_with_several_links_queues_each_and_names_the_rest() {
        let d = std::env::temp_dir().join(format!("dl-serve-submit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let e = Engine::open(&d, Default::default()).unwrap();
        let send = |v: Value| submit(&e, v.to_string().as_bytes(), Path::new("/out"));
        let r = send(json!({"text": "as audio https://a.example/1\nhttps://a.example/1 https://b.example/2 ftp://x/y", "folder": "Trips", "max_height": 480})).unwrap();
        let urls: Vec<&str> = r["jobs"].as_array().unwrap().iter().map(|j| j["url"].as_str().unwrap()).collect();
        assert_eq!(urls, ["https://a.example/1", "https://b.example/2"]);
        assert_eq!(r["skipped"], json!([{"url": "ftp://x/y", "reason": "unsupported"}]));
        assert_eq!((&r["job"], &r["job"]["folder"]), (&r["jobs"][0], &json!("Trips")));
        assert_eq!((&r["job"]["options"]["mode"], &r["job"]["options"]["max_height"]), (&json!("audio"), &json!(480)));
        // A single link still works, and its own words are not options.
        let r = send(json!({"url": "https://a.example/audio/playlist", "playlist": true})).unwrap();
        assert_eq!((&r["job"]["options"]["mode"], &r["job"]["options"]["playlist"]), (&json!("video"), &json!(true)));
        // A part and a stop time, with a link or a text; a part of a playlist is refused.
        let r = send(json!({"url": "https://a.example/part", "start": 1.5, "end": 90, "stop_after": 60})).unwrap();
        let o = &r["job"]["options"];
        assert_eq!((&o["start"], &o["end"], &o["stop_after"], &o["playlist"]), (&json!(1.5), &json!(90.0), &json!(60), &json!(false)));
        assert_eq!(send(json!({"text": "https://a.example/part2", "end": 5})).unwrap()["job"]["options"]["end"], json!(5.0));
        for bad in [json!({"start": 5, "end": 4}), json!({"start": 5, "playlist": true}), json!({"stop_after": 0}), json!({"stop_at": 5}), json!({"start": "5"})] {
            let mut v = bad.clone();
            v["url"] = json!("https://a.example/bad");
            assert_eq!(send(v).unwrap_err().0, 400, "{bad}");
        }
        let r = send(json!({"text": "ftp://x/y"})).unwrap();
        assert!(r["job"].is_null() && r["skipped"][0]["url"] == "ftp://x/y");
        for bad in [json!({}), json!({"url": "https://a.example", "text": "x"}), json!({"text": "nothing"}), json!({"url": "https://a.example", "out": "/etc"}), json!({"url": "https://a.example", "folder": "../x"})] {
            assert!(send(bad.clone()).is_err(), "{bad}");
        }
        std::fs::remove_dir_all(d).unwrap();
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
