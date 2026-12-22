//! Blocking HTTP client shared by extractors and downloaders.

use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use ureq::Agent;
use ureq::config::IpFamily;

type Response = ureq::http::Response<ureq::Body>;
type RedirectCache = HashMap<String, (Instant, Option<String>)>;

const MAX_REDIRECTS: usize = 10;
const MAX_RETRY_DELAY: Duration = Duration::from_secs(30);

pub const BROWSER_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36";

/// Largest text body (HTML, JSON or manifest) the engine will buffer.
pub(crate) const TEXT_LIMIT: u64 = 16 * 1024 * 1024;

/// How long `get_cached` reuses a page, and how many it keeps.
const CACHE_TTL: Duration = Duration::from_secs(120);
const CACHE_ENTRIES: usize = 32;
const CACHE_BYTES: usize = 8 * 1024 * 1024;
const CACHE_ENTRY_BYTES: usize = CACHE_BYTES / 4;

/// How long `open` reuses where a media URL redirected to (archive.org's redirect alone costs ~0.8 s,
/// paid on every ranged part otherwise), and how many such URLs it remembers.
const REDIRECT_TTL: Duration = Duration::from_secs(300);
const REDIRECT_ENTRIES: usize = 256;

#[derive(Clone)]
pub struct Http {
    agent: Agent,
    /// Pages fetched with `get_cached`, keyed by URL and headers.
    cache: Arc<Mutex<PageCache>>,
    /// Media URL → the URL its redirects ended at, for `open`; `None` when that target turned out
    /// to be single-use (Dropbox answers 403 on a second request to it).
    redirects: Arc<Mutex<RedirectCache>>,
    /// Refuse every request; see [`Http::offline`].
    offline: bool,
}

#[derive(Clone)]
pub struct Page {
    pub status: u16,
    /// Capped server-requested delay on HTTP 429 or 503.
    pub retry_after: Option<Duration>,
    pub final_url: String,
    pub content_type: String,
    pub body: String,
    /// `name=value` pairs from the response's Set-Cookie headers, joined for a Cookie header.
    pub cookies: String,
}

#[derive(Default)]
struct PageCache {
    entries: VecDeque<CachedPage>,
}

struct CachedPage {
    key: String,
    stored: Instant,
    page: Page,
    bytes: usize,
}

impl PageCache {
    fn get(&self, key: &str) -> Option<Page> {
        self.entries.iter().find(|e| e.key == key && e.stored.elapsed() < CACHE_TTL).map(|e| e.page.clone())
    }

    fn insert(&mut self, key: String, page: &Page) {
        // Cloning the page copies just the used bytes of its strings.
        let bytes = key.capacity() + page.body.len() + page.final_url.len() + page.content_type.len() + page.cookies.len();
        if bytes > CACHE_ENTRY_BYTES {
            return;
        }
        self.entries.retain(|e| e.key != key && e.stored.elapsed() < CACHE_TTL);
        let mut total: usize = self.entries.iter().map(|e| e.bytes).sum();
        while total + bytes > CACHE_BYTES || self.entries.len() >= CACHE_ENTRIES {
            total -= self.entries.pop_front().expect("cache has entries to evict").bytes;
        }
        self.entries.push_back(CachedPage { key, stored: Instant::now(), page: page.clone(), bytes });
    }
}

/// An open response whose body has not been read yet.
pub struct Stream {
    pub status: u16,
    /// Capped server-requested delay on HTTP 429 or 503.
    pub retry_after: Option<Duration>,
    pub final_url: String,
    pub content_type: String,
    pub content_length: Option<u64>,
    /// Inclusive bounds of the bytes a 206 returned, from a well-formed `Content-Range`.
    pub range: Option<(u64, u64)>,
    /// Total size from a well-formed `Content-Range` on a 206 or 416 answer.
    pub total: Option<u64>,
    pub content_disposition: Option<String>,
    /// What an `If-Range` can name to resume only the same file: a strong ETag, else Last-Modified (RFC 9110 13.1.5).
    pub validator: Option<String>,
    /// An endless live stream (Icecast/Shoutcast radio): `icy-*` headers and no length.
    pub live: bool,
    pub reader: Box<dyn Read + Send>,
}

pub type Headers<'a> = &'a [(&'a str, &'a str)];

impl Default for Http {
    fn default() -> Self {
        Self::new()
    }
}

impl Http {
    pub fn new() -> Self {
        Self { agent: Self::agent(IpFamily::Any), cache: Arc::default(), redirects: Arc::default(), offline: false }
    }

    /// The same client over IPv4 only.
    pub fn ipv4(&self) -> Self {
        Self { agent: Self::agent(IpFamily::Ipv4Only), ..self.clone() }
    }

    fn agent(family: IpFamily) -> Agent {
        Agent::config_builder()
            .ip_family(family)
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_per_read(Some(Duration::from_secs(60)))
            // Redirects are followed in `send`, so each hop gets its own Host line.
            .max_redirects(0)
            // HLS runs 8 segment workers and ranged downloads 4 per stream, several jobs at once:
            // keep their connections alive instead of the default 3 per host (a TLS handshake per request).
            .max_idle_connections(64)
            .max_idle_connections_per_host(32)
            // Each connection, idle ones too, keeps both buffers. The input one must hold a whole response header (64 KiB).
            .input_buffer_size(64 * 1024)
            .output_buffer_size(32 * 1024)
            .build()
            .into()
    }

    /// A client whose every request fails at once: an extractor run with it gets as far as reading the link.
    pub fn offline() -> Self {
        Self { offline: true, ..Self::new() }
    }

    fn header(resp: &ureq::http::Response<ureq::Body>, name: &str) -> Option<String> {
        resp.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string)
    }

    /// GET (or POST with `body`), following redirects. Header lines go out in a browser's order
    /// and casing: Cloudflare-fronted CDNs (Dailymotion) refuse lowercase or reordered names.
    /// Cookies set along a redirect chain go to later hops on the same origin (a
    /// SharePoint share link sets its guest cookie on the first 302), and are returned as `name=value`s.
    fn send(&self, url: &str, headers: Headers, mut body: Option<&str>) -> Result<(Response, String, Vec<String>), String> {
        if self.offline {
            return Err("offline".into());
        }
        let mut url = url.to_string();
        let mut headers: Vec<(String, String)> = headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let mut jar: Vec<String> = Vec::new();
        for hop in 0..=MAX_REDIRECTS {
            let refs: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            let lines = browser_headers(&url, &refs);
            let resp = match body {
                Some(b) => raw_headers(self.agent.post(&url), &lines).send(b),
                None => raw_headers(self.agent.get(&url), &lines).call(),
            }
            .map_err(|e| format!("request to {} failed: {e}", host_of(&url)))?;
            // Development aid: `DL_TRACE=1` lists every request (status, method, URL without its query) on stderr.
            if std::env::var_os("DL_TRACE").is_some() {
                eprintln!("TRACE {} {} {}", resp.status().as_u16(), if body.is_some() { "POST" } else { "GET" }, url.split('?').next().unwrap_or(&url));
            }
            let location = Self::header(&resp, "location");
            let (status, Some(location)) = (resp.status().as_u16(), location) else { return Ok((resp, url, jar)) };
            if !matches!(status, 301 | 302 | 303 | 307 | 308) {
                return Ok((resp, url, jar));
            }
            if hop == MAX_REDIRECTS {
                break;
            }
            let bad_redirect = |_| format!("bad redirect from {}", host_of(&url));
            let current = url::Url::parse(&url).map_err(bad_redirect)?;
            let next = current.join(&location).map_err(bad_redirect)?;
            if !matches!(next.scheme(), "http" | "https") {
                return Err(format!("unsupported redirect scheme {} from {}", next.scheme(), host_of(&url)));
            }
            if current.origin() != next.origin() {
                headers.retain(|(k, _)| !credential_header(k));
                jar.clear(); // earlier origins' cookies are not returned with this page
            } else {
                let set = set_cookies(&resp);
                if !set.is_empty() {
                    let old = headers.iter().position(|(k, _)| k.eq_ignore_ascii_case("cookie")).map(|i| headers.remove(i).1);
                    let names: Vec<&str> = set.iter().filter_map(|c| c.split('=').next()).collect();
                    let kept = old.iter().flat_map(|o| o.split("; ")).filter(|c| !names.contains(&c.split('=').next().unwrap_or(""))).map(str::to_string);
                    headers.push(("Cookie".into(), kept.chain(set.iter().cloned()).collect::<Vec<_>>().join("; ")));
                    jar.extend(set);
                }
            }
            if !matches!(status, 307 | 308) {
                body = None;
                headers.retain(|(k, _)| !k.eq_ignore_ascii_case("content-type"));
            }
            url = next.into();
        }
        Err(format!("too many redirects from {}", host_of(&url)))
    }

    pub fn get(&self, url: &str, headers: Headers) -> Result<Page, String> {
        let (mut resp, final_url, jar) = self.send(url, headers, None)?;
        Self::page(&mut resp, final_url, jar)
    }

    /// `get` that reuses a successful answer for `CACHE_TTL`: for pages every item of a playlist
    /// reads again (a multi-part video's page), and a preview followed by the download.
    pub fn get_cached(&self, url: &str, headers: Headers) -> Result<Page, String> {
        let key = format!("{url}\n{headers:?}");
        if let Some(page) = self.cache.lock().unwrap().get(&key) {
            return Ok(page);
        }
        let page = self.get(url, headers)?;
        if page.status == 200 {
            self.cache.lock().unwrap().insert(key, &page);
        }
        Ok(page)
    }

    pub fn post(&self, url: &str, headers: Headers, body: &str) -> Result<Page, String> {
        let (mut resp, final_url, jar) = self.send(url, headers, Some(body))?;
        Self::page(&mut resp, final_url, jar)
    }

    fn page(resp: &mut Response, final_url: String, mut jar: Vec<String>) -> Result<Page, String> {
        let status = resp.status().as_u16();
        let retry_after = retry_after(resp);
        let content_type = Self::header(resp, "content-type").unwrap_or_default();
        jar.extend(set_cookies(resp));
        let cookies = jar.join("; ");
        let body = resp
            .body_mut()
            .with_config()
            .limit(TEXT_LIMIT)
            .read_to_string()
            .map_err(|e| match e {
                ureq::Error::BodyExceedsLimit(_) => format!("Response text exceeds the {TEXT_LIMIT}-byte limit"),
                _ => format!("reading response failed: {e}"),
            })?;
        let is_hls = body.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}').starts_with("#EXTM3U")
            || content_type.to_ascii_lowercase().contains("mpegurl")
            || url::Url::parse(&final_url).is_ok_and(|u| {
                u.path().rsplit_once('.').is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("m3u8"))
            });
        if (200..300).contains(&status) && is_hls {
            crate::hls::check_limits(&body)?;
        }
        Ok(Page { status, retry_after, final_url, content_type, body, cookies })
    }

    pub fn post_json(&self, url: &str, headers: Headers, body: &serde_json::Value) -> Result<serde_json::Value, String> {
        let mut h: Vec<(&str, &str)> = headers.to_vec();
        h.push(("Content-Type", "application/json"));
        let page = self.post(url, &h, &body.to_string())?;
        if page.status >= 400 {
            return Err(format!("HTTP {} from {}", page.status, host_of(url)));
        }
        serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from {}: {e}", host_of(url)))
    }

    pub fn get_json(&self, url: &str, headers: Headers) -> Result<serde_json::Value, String> {
        let page = self.get(url, headers)?;
        if page.status >= 400 {
            return Err(format!("HTTP {} from {}", page.status, host_of(url)));
        }
        serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from {}: {e}", host_of(url)))
    }

    /// Open `url`, optionally for the byte range `start..=end`.
    /// Open a media stream. Where `url` redirected recently, go straight to the target (dropping
    /// Cookie and Authorization if it is on another origin, as a redirect would); a 4xx other than
    /// rate limiting can mean the target expired, so forget it and go through `url` again.
    pub fn open(&self, url: &str, headers: &[(String, String)], range: Option<(u64, Option<u64>)>) -> Result<Stream, String> {
        let known = self.redirects.lock().unwrap().get(url).filter(|(t, _)| t.elapsed() < REDIRECT_TTL).map(|(_, f)| f.clone());
        if let Some(Some(target)) = &known {
            let same_origin = url::Url::parse(url).ok().zip(url::Url::parse(target).ok())
                .is_some_and(|(from, to)| from.origin() == to.origin());
            let kept: Vec<(String, String)> = headers
                .iter()
                .filter(|(k, _)| same_origin || !credential_header(k))
                .cloned()
                .collect();
            match self.open_direct(target, &kept, range) {
                Ok(s) if !(400..500).contains(&s.status) || s.status == 429 => return Ok(s),
                // Expired or single-use: stop going straight there for this URL.
                _ => {
                    self.redirects.lock().unwrap().insert(url.to_string(), (Instant::now(), None));
                }
            }
        }
        let s = self.open_direct(url, headers, range)?;
        if s.final_url != url && (200..300).contains(&s.status) && known.is_none() {
            let mut map = self.redirects.lock().unwrap();
            if map.len() >= REDIRECT_ENTRIES {
                map.retain(|_, (t, _)| t.elapsed() < REDIRECT_TTL);
                if map.len() >= REDIRECT_ENTRIES {
                    map.clear();
                }
            }
            map.insert(url.to_string(), (Instant::now(), Some(s.final_url.clone())));
        }
        Ok(s)
    }

    fn open_direct(&self, url: &str, headers: &[(String, String)], range: Option<(u64, Option<u64>)>) -> Result<Stream, String> {
        let r = range.map(|(s, e)| match e {
            Some(e) => format!("bytes={s}-{e}"),
            None => format!("bytes={s}-"),
        });
        let mut h: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        if let Some(r) = &r {
            h.push(("Range", r));
        }
        let (resp, final_url, _) = self.send(url, &h, None).map_err(|e| e.replacen("request to", "download from", 1))?;
        let status = resp.status().as_u16();
        let retry_after = retry_after(&resp);
        let content_type = Self::header(&resp, "content-type").unwrap_or_default();
        let content_length = Self::header(&resp, "content-length").and_then(|v| v.parse().ok());
        let (range, total) = content_range(status, single_header(resp.headers(), "content-range"));
        let content_disposition = Self::header(&resp, "content-disposition");
        let validator = resume_validator(resp.headers());
        let live = status == 200 && content_length.is_none() && total.is_none() && resp.headers().keys().any(|k| k.as_str().starts_with("icy-"));
        let reader = Box::new(resp.into_body().into_reader());
        Ok(Stream { status, retry_after, final_url, content_type, content_length, range, total, content_disposition, validator, live, reader })
    }
}

fn credential_header(name: &str) -> bool {
    name.eq_ignore_ascii_case("cookie") || name.eq_ignore_ascii_case("authorization")
}

/// The bounds and total of a `Content-Range`: `bytes S-E/N` on a 206 (N may be `*`, unknown), `bytes */N` on a 416.
/// Anything else (another status, S > E, E >= N, extra text) gives neither.
fn content_range(status: u16, value: Option<&str>) -> (Option<(u64, u64)>, Option<u64>) {
    let number = |s: &str| (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<u64>().ok()).flatten();
    let Some((unit, rest)) = value.and_then(|v| v.split_once(' ')) else { return (None, None) };
    let Some((span, total)) = rest.split_once('/') else { return (None, None) };
    if !unit.eq_ignore_ascii_case("bytes") {
        return (None, None);
    }
    match (status, span.split_once('-')) {
        (416, None) if span == "*" => (None, number(total)),
        (206, Some((start, end))) => {
            let known = match total {
                "*" => None,
                _ => match number(total) {
                    Some(t) => Some(t),
                    None => return (None, None),
                },
            };
            match (number(start), number(end)) {
                (Some(s), Some(e)) if s <= e && known.is_none_or(|t| e < t) => (Some((s, e)), known),
                _ => (None, None),
            }
        }
        _ => (None, None),
    }
}

/// The `If-Range` validator: a strong ETag, else Last-Modified. A header that appears twice has
/// no single value to compare, so it counts as absent.
fn resume_validator(headers: &ureq::http::HeaderMap) -> Option<String> {
    let etag = single_header(headers, "etag").filter(|t| is_strong_etag(t));
    // shortcut: modification dates can miss same-second revisions, require a strong ETag if this occurs.
    let date = single_header(headers, "last-modified").filter(|d| httpdate::parse_http_date(d).is_ok());
    etag.or(date).map(str::to_string)
}

fn single_header<'a>(headers: &'a ureq::http::HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    match (values.next(), values.next()) {
        (Some(v), None) => v.to_str().ok(),
        _ => None,
    }
}

/// A strong entity tag (RFC 9110 8.8.3): quoted with no quote inside, so `W/` tags and lists fail.
fn is_strong_etag(tag: &str) -> bool {
    // shortcut: obs-text (non-ASCII) tags are refused, since `to_str` drops them; upgrade if a server sends such ETags.
    tag.strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .is_some_and(|t| t.bytes().all(|b| matches!(b, 0x21 | 0x23..=0x7e)))
}

fn retry_after(resp: &Response) -> Option<Duration> {
    if !matches!(resp.status().as_u16(), 429 | 503) {
        return None;
    }
    let value = resp.headers().get("retry-after")?.to_str().ok()?.trim();
    let delay = if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
        Duration::from_secs(value.parse().unwrap_or(u64::MAX))
    } else {
        httpdate::parse_http_date(value).ok()?.duration_since(SystemTime::now()).unwrap_or_default()
    };
    Some(delay.min(MAX_RETRY_DELAY))
}

/// The wait before a transient retry. The first retry has `attempt == 0`.
pub fn retry_delay(attempt: u32, retry_after: Option<Duration>) -> Duration {
    if let Some(delay) = retry_after {
        return delay.min(MAX_RETRY_DELAY);
    }
    let ceiling = (1u64 << attempt.min(5)).min(MAX_RETRY_DELAY.as_secs()) * 1000;
    let mut random = [0; 8];
    if aws_lc_rs::rand::fill(&mut random).is_err() {
        return Duration::from_millis(ceiling);
    }
    Duration::from_millis(u64::from_ne_bytes(random) % (ceiling + 1))
}

/// Wait before retrying, checking an available cancel flag at most every 100 ms.
/// Returns false when the caller should skip the retry.
pub fn wait_for_retry(delay: Duration, cancel: Option<&AtomicBool>) -> bool {
    let Some(cancel) = cancel else {
        std::thread::sleep(delay);
        return true;
    };
    let start = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        let remaining = delay.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return true;
        }
        std::thread::sleep(remaining.min(Duration::from_millis(100)));
    }
}

/// Header lines in browser order and casing: Host, User-Agent, Accept, Accept-Encoding (each
/// overridable by the caller), then the caller's headers.
fn browser_headers(url: &str, headers: Headers) -> Vec<(String, String)> {
    const FIXED: [(&str, &str); 3] = [("User-Agent", BROWSER_UA), ("Accept", "*/*"), ("Accept-Encoding", "gzip")];
    let mut out = Vec::with_capacity(headers.len() + 4);
    if let Some(u) = url::Url::parse(url).ok().filter(|u| u.host_str().is_some()) {
        let host = u.host_str().unwrap_or_default();
        out.push(("Host".to_string(), u.port().map_or(host.to_string(), |p| format!("{host}:{p}"))));
    }
    for (name, default) in FIXED {
        let v = headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map_or(default, |(_, v)| *v);
        out.push((name.to_string(), v.to_string()));
    }
    let own = |k: &str| k.eq_ignore_ascii_case("host") || FIXED.iter().any(|(n, _)| k.eq_ignore_ascii_case(n));
    out.extend(headers.iter().filter(|(k, _)| !own(k)).map(|(k, v)| (k.to_string(), v.to_string())));
    out
}

fn raw_headers<B>(mut req: ureq::RequestBuilder<B>, lines: &[(String, String)]) -> ureq::RequestBuilder<B> {
    for (k, v) in lines {
        req = req.header_raw(k, v.as_bytes());
    }
    req
}

/// `name=value` of each Set-Cookie header.
fn set_cookies(resp: &Response) -> Vec<String> {
    resp.headers().get_all("set-cookie").iter().filter_map(|v| v.to_str().ok()?.split(';').next().map(str::trim).map(str::to_string)).collect()
}

pub fn host_of(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_else(|| "server".into())
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};

    fn serve_requests(
        count: usize,
        mut reply: impl FnMut(&str) -> String + Send + 'static,
    ) -> (String, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            for _ in 0..count {
                let (mut socket, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(&socket);
                let mut request = String::new();
                loop {
                    let mut line = String::new();
                    let end = reader.read_line(&mut line).unwrap() <= 2;
                    request.push_str(&line);
                    if end {
                        break;
                    }
                }
                let response = reply(&request);
                socket.write_all(response.as_bytes()).unwrap();
            }
        });
        (base, server)
    }

    #[test]
    fn retry_after_is_exposed_for_rate_limiting_and_unavailability() {
        use super::{Http, MAX_RETRY_DELAY};
        use std::time::{Duration, SystemTime};

        let future = httpdate::fmt_http_date(SystemTime::now() + Duration::from_secs(120));
        let (base, server) = serve_requests(6, move |request| {
            let (status, header) = match request.split_whitespace().nth(1).unwrap() {
                "/seconds" => ("429 Too Many Requests", "3"),
                "/date" => ("503 Service Unavailable", future.as_str()),
                "/past" => ("503 Service Unavailable", "Sun, 06 Nov 1994 08:49:37 GMT"),
                "/overflow" => ("429 Too Many Requests", "9999999999999999999999999"),
                "/invalid" => ("503 Service Unavailable", "soon"),
                "/forbidden" => ("403 Forbidden", "12"),
                _ => unreachable!(),
            };
            format!("HTTP/1.1 {status}\r\nRetry-After: {header}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        });
        let http = Http::new();
        for (path, expected) in [
            ("seconds", Some(Duration::from_secs(3))),
            ("past", Some(Duration::ZERO)),
            ("overflow", Some(MAX_RETRY_DELAY)),
            ("invalid", None),
            ("forbidden", None),
        ] {
            assert_eq!(http.get(&format!("{base}/{path}"), &[]).unwrap().retry_after, expected);
        }
        assert_eq!(http.open(&format!("{base}/date"), &[], None).unwrap().retry_after, Some(MAX_RETRY_DELAY));
        server.join().unwrap();
    }

    #[test]
    fn cached_redirect_returns_rate_limit_without_retrying_the_original_url() {
        use super::Http;
        use std::time::Duration;

        let mut calls = ["/origin", "/target", "/target"].into_iter();
        let (base, server) = serve_requests(3, move |request| {
            let path = request.split_whitespace().nth(1).unwrap();
            assert_eq!(Some(path), calls.next());
            let head = match path {
                "/origin" => "302 Found\r\nLocation: /target",
                _ if calls.len() == 1 => "200 OK",
                _ => "429 Too Many Requests\r\nRetry-After: 8",
            };
            format!("HTTP/1.1 {head}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        });
        let http = Http::new();
        let url = format!("{base}/origin");
        assert_eq!(http.open(&url, &[], None).unwrap().status, 200);
        let limited = http.open(&url, &[], None).unwrap();
        assert_eq!((limited.status, limited.retry_after), (429, Some(Duration::from_secs(8))));
        server.join().unwrap();
    }

    #[test]
    fn retry_backoff_is_bounded_and_can_be_canceled() {
        use super::{MAX_RETRY_DELAY, retry_delay, wait_for_retry};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::{Duration, Instant};

        assert_eq!(retry_delay(10, Some(Duration::from_secs(3))), Duration::from_secs(3));
        assert_eq!(retry_delay(0, Some(Duration::from_secs(100))), MAX_RETRY_DELAY);
        for (attempt, ceiling) in [(0, 1), (1, 2), (2, 4), (u32::MAX, 30)] {
            assert!(retry_delay(attempt, None) <= Duration::from_secs(ceiling));
        }
        let cancel = AtomicBool::new(false);
        let start = Instant::now();
        thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_millis(20));
                cancel.store(true, Ordering::Relaxed);
            });
            assert!(!wait_for_retry(Duration::from_secs(2), Some(&cancel)));
        });
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(wait_for_retry(Duration::ZERO, None));
    }

    #[test]
    fn http_reports_hls_limits_before_returning_a_playlist() {
        let (base, server) = serve_requests(2, |request| {
            let body = if request.starts_with("GET /segments ") {
                "#EXTM3U\n".to_string() + &"seg.ts\n".repeat(crate::hls::MAX_SEGMENTS + 1)
            } else {
                "x".repeat(super::TEXT_LIMIT as usize + 1)
            };
            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
        });
        let http = super::Http::new();
        let count_err = http.get(&format!("{base}/segments"), &[]).err().unwrap();
        assert!(count_err.contains("200000-segment limit"), "{count_err}");
        let size_err = http.get(&format!("{base}/size.m3u8"), &[]).err().unwrap();
        assert!(size_err.contains("16777216-byte limit"), "{size_err}");
        server.join().unwrap();
    }

    fn cache_page(size: usize) -> super::Page {
        super::Page {
            status: 200,
            retry_after: None,
            final_url: "https://example.com/page".into(),
            content_type: "text/html".into(),
            body: "x".repeat(size),
            cookies: String::new(),
        }
    }

    #[test]
    fn cache_evicts_oldest_pages_to_fit_byte_budget() {
        use super::{CACHE_BYTES, CACHE_ENTRY_BYTES, PageCache};

        let mut cache = PageCache::default();
        let large = cache_page(CACHE_ENTRY_BYTES - 1024);
        let small = cache_page(CACHE_ENTRY_BYTES / 2);
        cache.insert("oldest".into(), &small);
        cache.insert("second".into(), &small);
        for i in 0..4 {
            cache.insert(i.to_string(), &large);
        }
        assert!(cache.get("oldest").is_none());
        assert!(cache.get("second").is_none());
        assert!(cache.get("0").is_some());
        assert_eq!(cache.entries.len(), 4);
        assert!(cache.entries.iter().map(|e| e.bytes).sum::<usize>() <= CACHE_BYTES);

        cache.insert("oversized".into(), &cache_page(CACHE_ENTRY_BYTES + 1));
        assert!(cache.get("oversized").is_none());
        assert_eq!(cache.entries.len(), 4);
    }

    #[test]
    fn cache_expires_replaces_and_limits_small_entries() {
        use super::{CACHE_ENTRIES, CACHE_TTL, PageCache};
        use std::time::Instant;

        let mut cache = PageCache::default();
        let small = cache_page(2);
        cache.insert("expired".into(), &small);
        cache.entries[0].stored = Instant::now() - CACHE_TTL;
        assert!(cache.get("expired").is_none());
        for i in 0..=CACHE_ENTRIES {
            cache.insert(i.to_string(), &small);
        }
        assert!(cache.get("0").is_none());
        cache.insert("1".into(), &cache_page(5));
        assert_eq!(cache.get("1").unwrap().body.len(), 5);
        assert_eq!(cache.entries.len(), CACHE_ENTRIES);
        assert!(cache.entries.iter().all(|e| e.key != "expired"));
    }

    #[test]
    fn browser_header_order() {
        let h = super::browser_headers("https://a.example:8443/x", &[("referer", "r"), ("User-Agent", "ua"), ("Cookie", "c=1")]);
        let names: Vec<&str> = h.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(names, ["Host", "User-Agent", "Accept", "Accept-Encoding", "referer", "Cookie"]);
        assert_eq!(h[0].1, "a.example:8443");
        assert_eq!(h[1].1, "ua");
    }

    #[test]
    fn redirects_reject_non_http_schemes() {
        let (base, server) = serve_requests(1, |_| {
            "HTTP/1.1 302 Found\r\nLocation: file:///some/path\r\nContent-Length: 0\r\n\r\n".into()
        });
        let err = super::Http::new().get(&base, &[]).err().unwrap();
        assert!(err.contains("unsupported redirect scheme file"), "{err}");
        server.join().unwrap();
    }

    #[test]
    fn redirects_stop_at_the_hop_limit() {
        use super::{Http, MAX_REDIRECTS};

        let mut hop = 0;
        let (base, server) = serve_requests(2 * (MAX_REDIRECTS + 1), move |request| {
            hop += 1;
            let head = if hop == MAX_REDIRECTS + 1 && request.starts_with("GET /finite ") {
                "200 OK"
            } else if request.starts_with("GET /finite ") {
                "302 Found\r\nLocation: /finite"
            } else {
                "302 Found\r\nLocation: /loop"
            };
            format!("HTTP/1.1 {head}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        });
        let http = Http::new();
        assert_eq!(http.get(&format!("{base}/finite"), &[]).unwrap().status, 200);
        let err = http.get(&format!("{base}/loop"), &[]).err().unwrap();
        assert!(err.contains("too many redirects"), "{err}");
        server.join().unwrap();
    }

    #[test]
    fn redirect_and_cached_target_strip_credentials_on_origin_change() {
        // A different port is a different origin even on the same host.
        let (target, target_server) = serve_requests(2, |request| {
            assert!(request.starts_with("GET /file "));
            assert!(!request.lines().filter_map(|l| l.split_once(':')).any(|(name, _)| super::credential_header(name)));
            "HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into()
        });
        let (base, origin_server) = serve_requests(2, move |request| {
            let names: Vec<_> = request.lines().filter_map(|l| l.split_once(':')).map(|(name, _)| name.to_ascii_lowercase()).collect();
            assert!(names.iter().any(|name| name == "authorization"));
            assert!(names.iter().any(|name| name == "cookie"));
            let location = if request.starts_with("GET /origin ") { "/next".into() } else { format!("{target}/file") };
            format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        });
        let url = format!("{base}/origin");
        let headers = [("aUtHoRiZaTiOn".into(), "example".into()), ("cOoKiE".into(), "example=1".into())];
        let http = super::Http::new();
        for _ in 0..2 {
            assert_eq!(http.open(&url, &headers, None).unwrap().status, 200);
        }
        origin_server.join().unwrap();
        target_server.join().unwrap();
    }

    /// A local server: `/reuse` redirects to a reusable target, `/once` to a fresh single-use one.
    fn serve() -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        use std::io::{BufRead, BufReader, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let seen = log.clone();
        std::thread::spawn(move || {
            let (mut tokens, mut used) = (0, std::collections::HashSet::new());
            for c in l.incoming().flatten() {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                while { let mut h = String::new(); r.read_line(&mut h).unwrap() > 2 } {}
                let path = line.split(' ').nth(1).unwrap_or("").to_string();
                seen.lock().unwrap().push(path.clone());
                let head = match path.as_str() {
                    "/reuse" => "302 Found\r\nLocation: /reuse-target".to_string(),
                    "/once" => { tokens += 1; format!("302 Found\r\nLocation: /once-target?t={tokens}") }
                    p if p == "/reuse-target" || (p.starts_with("/once-target") && used.insert(p.to_string())) => "206 Partial Content\r\nContent-Range: bytes 0-1/2".into(),
                    _ => "403 Forbidden".into(),
                };
                let _ = write!(&c, "HTTP/1.1 {head}\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
            }
        });
        (base, log)
    }

    #[test]
    fn redirect_targets_are_reused_unless_single_use() {
        let (base, log) = serve();
        let http = super::Http::new();
        let statuses = |path: &str| (0..3).map(|_| http.open(&format!("{base}{path}"), &[], Some((0, Some(1)))).unwrap().status).collect::<Vec<_>>();
        assert_eq!(statuses("/reuse"), [206, 206, 206]);
        // One redirect, then straight to the target.
        assert_eq!(log.lock().unwrap().drain(..).collect::<Vec<_>>(), ["/reuse", "/reuse-target", "/reuse-target", "/reuse-target"]);
        assert_eq!(statuses("/once"), [206, 206, 206]);
        // The reused target is refused once; after that every request goes through the redirect.
        let paths = log.lock().unwrap().clone();
        assert_eq!(paths.iter().filter(|p| p.starts_with("/once-target")).count(), 4);
        assert_eq!(paths.len(), 7);
    }

    #[test]
    fn redirect_keeps_cookies_set_on_the_way() {
        use std::io::{BufRead, BufReader, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let (base, other) = (format!("http://127.0.0.1:{port}"), format!("http://localhost:{port}"));
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let (mut line, mut cookie) = (String::new(), String::new());
                r.read_line(&mut line).unwrap();
                loop {
                    let mut h = String::new();
                    if r.read_line(&mut h).unwrap() <= 2 { break }
                    if let Some(v) = h.strip_prefix("Cookie: ").or_else(|| h.strip_prefix("cookie: ")) { cookie = v.trim().into() }
                }
                let head = match (line.split(' ').nth(1).unwrap_or(""), cookie.as_str()) {
                    ("/share", "a=old") => "302 Found\r\nSet-Cookie: s=1; path=/\r\nSet-Cookie: a=new\r\nLocation: /file".into(),
                    ("/file", "s=1; a=new") => "200 OK".to_string(),
                    ("/away", _) => format!("302 Found\r\nSet-Cookie: t=1\r\nLocation: {}/file", other),
                    (_, c) => format!("403 Forbidden\r\nX-Got: {c}"),
                };
                let _ = write!(&c, "HTTP/1.1 {head}\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
            }
        });
        let page = super::Http::new().get(&format!("{base}/share"), &[("Cookie", "a=old")]).unwrap();
        assert_eq!(page.status, 200);
        assert_eq!(page.cookies, "s=1; a=new");
        // A hop to another host gets neither the Cookie header nor the cookies set before it.
        let page = super::Http::new().get(&format!("{base}/away"), &[("Cookie", "a=old")]).unwrap();
        assert_eq!((page.status, page.cookies.as_str()), (403, ""));
    }

    #[test]
    fn content_range_is_read_only_when_well_formed() {
        use super::content_range;

        assert_eq!(content_range(206, Some("bytes 10-19/100")), (Some((10, 19)), Some(100)));
        assert_eq!(content_range(206, Some("bytes 0-0/1")), (Some((0, 0)), Some(1)));
        assert_eq!(content_range(416, Some("bytes */100")), (None, Some(100)));
        assert_eq!(content_range(206, Some("bytes 0-1/*")), (Some((0, 1)), None));
        assert_eq!(content_range(206, None), (None, None));
        for (status, value) in [
            (206, "bytes 19-10/100"),
            (206, "bytes 19-10/*"),
            (206, "bytes 10-100/100"),
            (206, "bytes +10-19/100"),
            (206, "bytes 10-19/+100"),
            (206, "bytes 10-19 /100"),
            (206, "bytes  10-19/100"),
            (206, "bytes 10-19/100/1"),
            (206, "bytes 10-19"),
            (206, "bytes 10-19/"),
            (206, "bytes 10-19/99999999999999999999999"),
            (206, "bytes */100"),
            (416, "bytes 10-19/100"),
            (416, "bytes */"),
            (200, "bytes 10-19/100"),
            (206, "items 10-19/100"),
        ] {
            assert_eq!(content_range(status, Some(value)), (None, None), "{status} {value}");
        }
    }

    #[test]
    fn if_range_validator_is_a_strong_etag_or_a_dated_last_modified() {
        use super::resume_validator;
        use ureq::http::{HeaderMap, HeaderName, HeaderValue};

        const DATE: &str = "Sun, 06 Nov 1994 08:49:37 GMT";
        let check = |pairs: &[(&str, &str)]| {
            let mut map = HeaderMap::new();
            for (name, value) in pairs {
                map.append(HeaderName::from_bytes(name.as_bytes()).unwrap(), HeaderValue::from_str(value).unwrap());
            }
            resume_validator(&map)
        };
        assert_eq!(check(&[("etag", "\"v1\""), ("last-modified", DATE)]).as_deref(), Some("\"v1\""));
        assert_eq!(check(&[("etag", "\"a,b\"")]).as_deref(), Some("\"a,b\""));
        assert_eq!(check(&[("etag", "\"\"")]).as_deref(), Some("\"\""));
        // Weak, unquoted or multi-value ETags fall back to Last-Modified.
        for etag in ["W/\"v1\"", "v1", "\"a\", \"b\"", "\"v1\"x\""] {
            assert_eq!(check(&[("etag", etag), ("last-modified", DATE)]).as_deref(), Some(DATE), "{etag}");
        }
        assert_eq!(check(&[("etag", "\"v1\""), ("etag", "\"v1\""), ("last-modified", DATE)]).as_deref(), Some(DATE));
        // With neither a strong ETag nor a parseable date, there is no validator.
        assert_eq!(check(&[("etag", "W/\"v1\"")]), None);
        assert_eq!(check(&[("last-modified", "yesterday")]), None);
        assert_eq!(check(&[("last-modified", DATE), ("last-modified", DATE)]), None);
        assert_eq!(check(&[]), None);
    }

    #[test]
    fn open_exposes_range_total_and_validator_from_the_response() {
        use super::Http;

        let (base, server) = serve_requests(3, |request| {
            let date = "Last-Modified: Sun, 06 Nov 1994 08:49:37 GMT";
            match request.split_whitespace().nth(1).unwrap() {
                "/valid" => "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 10-19/100\r\nETag: \"v1\"\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123456789".into(),
                "/unsatisfied" => format!("HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */100\r\n{date}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
                _ => format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-1/2\r\nETag: W/\"v1\"\r\n{date}\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"),
            }
        });
        let http = Http::new();
        let valid = http.open(&format!("{base}/valid"), &[], Some((10, Some(19)))).unwrap();
        assert_eq!((valid.status, valid.range, valid.total), (206, Some((10, 19)), Some(100)));
        assert_eq!(valid.validator.as_deref(), Some("\"v1\""));
        let unsatisfied = http.open(&format!("{base}/unsatisfied"), &[], Some((100, None))).unwrap();
        assert_eq!((unsatisfied.status, unsatisfied.range, unsatisfied.total), (416, None, Some(100)));
        assert_eq!(unsatisfied.validator.as_deref(), Some("Sun, 06 Nov 1994 08:49:37 GMT"));
        let weak = http.open(&format!("{base}/weak"), &[], Some((0, Some(1)))).unwrap();
        assert_eq!((weak.range, weak.total), (Some((0, 1)), Some(2)));
        assert_eq!(weak.validator.as_deref(), Some("Sun, 06 Nov 1994 08:49:37 GMT"));
        server.join().unwrap();
    }
}
