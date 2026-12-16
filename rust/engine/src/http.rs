//! Blocking HTTP client shared by extractors and downloaders.

use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use ureq::Agent;

type Response = ureq::http::Response<ureq::Body>;

const MAX_REDIRECTS: usize = 10;

pub const BROWSER_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36";

/// Largest text body (HTML/JSON) the engine will buffer.
const TEXT_LIMIT: u64 = 16 * 1024 * 1024;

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
    redirects: Arc<Mutex<HashMap<String, (Instant, Option<String>)>>>,
}

#[derive(Clone)]
pub struct Page {
    pub status: u16,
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
    pub final_url: String,
    pub content_type: String,
    pub content_length: Option<u64>,
    /// Total size from `Content-Range`, when the server honoured a range request.
    pub total: Option<u64>,
    pub content_disposition: Option<String>,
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
        let agent: Agent = Agent::config_builder()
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
            .build()
            .into();
        Self { agent, cache: Arc::default(), redirects: Arc::default() }
    }

    fn header(resp: &ureq::http::Response<ureq::Body>, name: &str) -> Option<String> {
        resp.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string)
    }

    /// GET (or POST with `body`), following redirects. Header lines go out in a browser's order
    /// and casing: Cloudflare-fronted CDNs (Dailymotion) refuse lowercase or reordered names.
    /// Cookies set along a redirect chain go to later hops on the same host, as in a browser (a
    /// SharePoint share link sets its guest cookie on the first 302), and are returned as `name=value`s.
    fn send(&self, url: &str, headers: Headers, mut body: Option<&str>) -> Result<(Response, String, Vec<String>), String> {
        let mut url = url.to_string();
        let mut headers: Vec<(String, String)> = headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let mut jar: Vec<String> = Vec::new();
        for _ in 0..=MAX_REDIRECTS {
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
            let set = set_cookies(&resp);
            let next = url::Url::parse(&url).and_then(|b| b.join(&location)).map_err(|_| format!("bad redirect from {}", host_of(&url)))?.to_string();
            if host_of(&next) != host_of(&url) {
                headers.retain(|(k, _)| !k.eq_ignore_ascii_case("cookie") && !k.eq_ignore_ascii_case("authorization"));
                jar.clear(); // earlier hosts' cookies are not returned with this host's page
            } else if !set.is_empty() {
                let old = headers.iter().position(|(k, _)| k.eq_ignore_ascii_case("cookie")).map(|i| headers.remove(i).1);
                let names: Vec<&str> = set.iter().filter_map(|c| c.split('=').next()).collect();
                let kept = old.iter().flat_map(|o| o.split("; ")).filter(|c| !names.contains(&c.split('=').next().unwrap_or(""))).map(str::to_string);
                headers.push(("Cookie".into(), kept.chain(set.iter().cloned()).collect::<Vec<_>>().join("; ")));
                jar.extend(set);
            }
            if !matches!(status, 307 | 308) {
                body = None;
                headers.retain(|(k, _)| !k.eq_ignore_ascii_case("content-type"));
            }
            url = next;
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
        let content_type = Self::header(resp, "content-type").unwrap_or_default();
        jar.extend(set_cookies(resp));
        let cookies = jar.join("; ");
        let body = resp
            .body_mut()
            .with_config()
            .limit(TEXT_LIMIT)
            .read_to_string()
            .map_err(|e| format!("reading response failed: {e}"))?;
        Ok(Page { status, final_url, content_type, body, cookies })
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
    /// Cookie and Authorization if it is on another host, as a redirect would); a 4xx there means the
    /// target expired, so forget it and go through `url` again.
    pub fn open(&self, url: &str, headers: &[(String, String)], range: Option<(u64, Option<u64>)>) -> Result<Stream, String> {
        let known = self.redirects.lock().unwrap().get(url).filter(|(t, _)| t.elapsed() < REDIRECT_TTL).map(|(_, f)| f.clone());
        if let Some(Some(target)) = &known {
            let cross = host_of(target) != host_of(url);
            let kept: Vec<(String, String)> = headers
                .iter()
                .filter(|(k, _)| !cross || !(k.eq_ignore_ascii_case("cookie") || k.eq_ignore_ascii_case("authorization")))
                .cloned()
                .collect();
            match self.open_direct(target, &kept, range) {
                Ok(s) if !(400..500).contains(&s.status) => return Ok(s),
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
        let content_type = Self::header(&resp, "content-type").unwrap_or_default();
        let content_length = Self::header(&resp, "content-length").and_then(|v| v.parse().ok());
        let total = Self::header(&resp, "content-range").and_then(|v| v.rsplit('/').next().and_then(|t| t.parse().ok()));
        let content_disposition = Self::header(&resp, "content-disposition");
        let live = status == 200 && content_length.is_none() && total.is_none() && resp.headers().keys().any(|k| k.as_str().starts_with("icy-"));
        let reader = Box::new(resp.into_body().into_reader());
        Ok(Stream { status, final_url, content_type, content_length, total, content_disposition, live, reader })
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
    fn cache_page(size: usize) -> super::Page {
        super::Page {
            status: 200,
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
}
