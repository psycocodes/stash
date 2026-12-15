//! Blocking HTTP client shared by extractors and downloaders.

use std::collections::HashMap;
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

#[derive(Clone)]
pub struct Http {
    agent: Agent,
    /// Pages fetched with `get_cached`, keyed by URL and headers.
    cache: Arc<Mutex<HashMap<String, (Instant, Page)>>>,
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

/// An open response whose body has not been read yet.
pub struct Stream {
    pub status: u16,
    pub final_url: String,
    pub content_type: String,
    pub content_length: Option<u64>,
    /// Total size from `Content-Range`, when the server honoured a range request.
    pub total: Option<u64>,
    pub content_disposition: Option<String>,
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
        Self { agent, cache: Arc::default() }
    }

    fn header(resp: &ureq::http::Response<ureq::Body>, name: &str) -> Option<String> {
        resp.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string)
    }

    /// GET (or POST with `body`), following redirects. Header lines go out in a browser's order
    /// and casing: Cloudflare-fronted CDNs (Dailymotion) refuse lowercase or reordered names.
    fn send(&self, url: &str, headers: Headers, mut body: Option<&str>) -> Result<(Response, String), String> {
        let mut url = url.to_string();
        let mut headers: Vec<(&str, &str)> = headers.to_vec();
        for _ in 0..=MAX_REDIRECTS {
            let lines = browser_headers(&url, &headers);
            let resp = match body {
                Some(b) => raw_headers(self.agent.post(&url), &lines).send(b),
                None => raw_headers(self.agent.get(&url), &lines).call(),
            }
            .map_err(|e| format!("request to {} failed: {e}", host_of(&url)))?;
            let location = Self::header(&resp, "location");
            let (status, Some(location)) = (resp.status().as_u16(), location) else { return Ok((resp, url)) };
            if !matches!(status, 301 | 302 | 303 | 307 | 308) {
                return Ok((resp, url));
            }
            let next = url::Url::parse(&url).and_then(|b| b.join(&location)).map_err(|_| format!("bad redirect from {}", host_of(&url)))?.to_string();
            if host_of(&next) != host_of(&url) {
                headers.retain(|(k, _)| !k.eq_ignore_ascii_case("cookie") && !k.eq_ignore_ascii_case("authorization"));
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
        let (mut resp, final_url) = self.send(url, headers, None)?;
        Self::page(&mut resp, final_url)
    }

    /// `get` that reuses a successful answer for `CACHE_TTL`: for pages every item of a playlist
    /// reads again (a multi-part video's page), and a preview followed by the download.
    pub fn get_cached(&self, url: &str, headers: Headers) -> Result<Page, String> {
        let key = format!("{url}\n{headers:?}");
        if let Some((t, p)) = self.cache.lock().unwrap().get(&key) {
            if t.elapsed() < CACHE_TTL {
                return Ok(p.clone());
            }
        }
        let page = self.get(url, headers)?;
        if page.status == 200 {
            let mut c = self.cache.lock().unwrap();
            c.retain(|_, (t, _)| t.elapsed() < CACHE_TTL);
            if c.len() >= CACHE_ENTRIES {
                let oldest = c.iter().min_by_key(|(_, (t, _))| *t).map(|(k, _)| k.clone());
                oldest.map(|k| c.remove(&k));
            }
            c.insert(key, (Instant::now(), page.clone()));
        }
        Ok(page)
    }

    pub fn post(&self, url: &str, headers: Headers, body: &str) -> Result<Page, String> {
        let (mut resp, final_url) = self.send(url, headers, Some(body))?;
        Self::page(&mut resp, final_url)
    }

    fn page(resp: &mut Response, final_url: String) -> Result<Page, String> {
        let status = resp.status().as_u16();
        let content_type = Self::header(resp, "content-type").unwrap_or_default();
        let cookies = resp
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|v| v.to_str().ok()?.split(';').next().map(str::trim).map(str::to_string))
            .collect::<Vec<_>>()
            .join("; ");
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
    pub fn open(&self, url: &str, headers: &[(String, String)], range: Option<(u64, Option<u64>)>) -> Result<Stream, String> {
        let r = range.map(|(s, e)| match e {
            Some(e) => format!("bytes={s}-{e}"),
            None => format!("bytes={s}-"),
        });
        let mut h: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        if let Some(r) = &r {
            h.push(("Range", r));
        }
        let (resp, final_url) = self.send(url, &h, None).map_err(|e| e.replacen("request to", "download from", 1))?;
        let status = resp.status().as_u16();
        let content_type = Self::header(&resp, "content-type").unwrap_or_default();
        let content_length = Self::header(&resp, "content-length").and_then(|v| v.parse().ok());
        let total = Self::header(&resp, "content-range").and_then(|v| v.rsplit('/').next().and_then(|t| t.parse().ok()));
        let content_disposition = Self::header(&resp, "content-disposition");
        let reader = Box::new(resp.into_body().into_reader());
        Ok(Stream { status, final_url, content_type, content_length, total, content_disposition, reader })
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

pub fn host_of(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_else(|| "server".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn browser_header_order() {
        let h = super::browser_headers("https://a.example:8443/x", &[("referer", "r"), ("User-Agent", "ua"), ("Cookie", "c=1")]);
        let names: Vec<&str> = h.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(names, ["Host", "User-Agent", "Accept", "Accept-Encoding", "referer", "Cookie"]);
        assert_eq!(h[0].1, "a.example:8443");
        assert_eq!(h[1].1, "ua");
    }
}
