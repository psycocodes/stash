//! Blocking HTTP client shared by extractors and downloaders.

use std::io::Read;
use std::time::Duration;
use ureq::{Agent, ResponseExt};

pub const BROWSER_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36";

/// Largest text body (HTML/JSON) the engine will buffer.
const TEXT_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Clone)]
pub struct Http {
    agent: Agent,
}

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
            .user_agent(BROWSER_UA)
            .build()
            .into();
        Self { agent }
    }

    fn header(resp: &ureq::http::Response<ureq::Body>, name: &str) -> Option<String> {
        resp.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string)
    }

    pub fn get(&self, url: &str, headers: Headers) -> Result<Page, String> {
        let mut req = self.agent.get(url);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let mut resp = req.call().map_err(|e| format!("request to {} failed: {e}", host_of(url)))?;
        Self::page(&mut resp)
    }

    pub fn post(&self, url: &str, headers: Headers, body: &str) -> Result<Page, String> {
        let mut req = self.agent.post(url);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let mut resp = req.send(body).map_err(|e| format!("request to {} failed: {e}", host_of(url)))?;
        Self::page(&mut resp)
    }

    fn page(resp: &mut ureq::http::Response<ureq::Body>) -> Result<Page, String> {
        let status = resp.status().as_u16();
        let final_url = resp.get_uri().to_string();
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
        let mut req = self.agent.get(url);
        for (k, v) in headers {
            req = req.header(k.as_str(), v.as_str());
        }
        if let Some((s, e)) = range {
            let r = match e {
                Some(e) => format!("bytes={s}-{e}"),
                None => format!("bytes={s}-"),
            };
            req = req.header("Range", &r);
        }
        let resp = req.call().map_err(|e| format!("download from {} failed: {e}", host_of(url)))?;
        let status = resp.status().as_u16();
        let final_url = resp.get_uri().to_string();
        let content_type = Self::header(&resp, "content-type").unwrap_or_default();
        let content_length = Self::header(&resp, "content-length").and_then(|v| v.parse().ok());
        let total = Self::header(&resp, "content-range").and_then(|v| v.rsplit('/').next().and_then(|t| t.parse().ok()));
        let content_disposition = Self::header(&resp, "content-disposition");
        let reader = Box::new(resp.into_body().into_reader());
        Ok(Stream { status, final_url, content_type, content_length, total, content_disposition, reader })
    }
}

pub fn host_of(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_else(|| "server".into())
}
