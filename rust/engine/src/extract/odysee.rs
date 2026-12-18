//! Odysee / LBRY videos and audio: the claim is resolved through the public LBRY API proxy
//! (`resolve` for metadata, `get` for the streaming URL), which serves the original file or
//! redirects to HLS. Channels and livestreams are not supported.
//!
//! Independent implementation; yt-dlp's `lbry.py` (Unlicense) was read for the API methods and
//! the URL-to-claim mapping. Verified live on 2026-12-15.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::{json, Value};

pub const NAME: &str = "odysee";

pub fn matches(host: &str) -> bool {
    matches!(host, "odysee.com" | "www.odysee.com" | "lbry.tv" | "www.lbry.tv")
}

/// `lbry://` URI for a page path: `@Chan:1/name:2` → `lbry://@Chan#1/name#2`, `$/embed/name/claim` → `lbry://name:claim`.
fn lbry_uri(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let path = percent_decode(u.path().trim_matches('/'));
    let path = path.strip_prefix("$/embed/").or(path.strip_prefix("$/download/")).unwrap_or(&path);
    if path.is_empty() || path.starts_with('$') {
        return None;
    }
    Some(format!("lbry://{}", if path.starts_with('@') { path.replace(':', "#") } else { path.replace('/', ":") }))
}

fn percent_decode(s: &str) -> String {
    url::form_urlencoded::parse(format!("x={}", s.replace('+', "%2B")).as_bytes()).next().map(|(_, v)| v.into_owned()).unwrap_or_default()
}

fn call(http: &Http, method: &str, params: Value) -> Result<Value, String> {
    let body = json!({ "method": method, "params": params }).to_string();
    let page = http.post("https://api.lbry.tv/api/v1/proxy", &[("Content-Type", "application/json-rpc")], &body)?;
    let r: Value = serde_json::from_str(&page.body).map_err(|_| format!("Odysee answered HTTP {} without data", page.status))?;
    if let Some(e) = r.get("error").filter(|e| !e.is_null()) {
        return Err(format!("Odysee says: {}", e["message"].as_str().unwrap_or("unknown error")));
    }
    Ok(r["result"].clone())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let uri = lbry_uri(url).ok_or("Unsupported Odysee link: expected a video or audio page")?;
    let r = call(http, "resolve", json!({ "urls": uri }))?;
    let c = &r[&uri];
    if let Some(e) = c["error"].as_object() {
        return Err(format!("Odysee could not find this: {}", e.get("text").and_then(Value::as_str).unwrap_or("not found")));
    }
    let v = &c["value"];
    let kind = v["stream_type"].as_str().unwrap_or("");
    if !matches!(kind, "video" | "audio") {
        return Err(if c["value_type"] == "channel" { "Odysee channels are not supported; open one of its videos".into() } else { format!("Unsupported Odysee content type: {}", if kind.is_empty() { "unknown" } else { kind }) });
    }
    let claim = c["claim_id"].as_str().ok_or("Odysee gave no claim id")?.to_string();
    let stream = call(http, "get", json!({ "uri": uri }))?;
    let src = stream["streaming_url"].as_str().ok_or("Odysee gave no stream (the file may be paid or removed)")?;
    // The streaming URL either serves the original file or redirects to an HLS rendition.
    let probe = http.open(src, &[("Referer".into(), "https://odysee.com/".into())], Some((0, Some(0))))?;
    let format = if probe.final_url.contains(".m3u8") || probe.content_type.contains("mpegurl") {
        hls_format(&probe.final_url)
    } else {
        let ext = v.pointer("/source/name").and_then(Value::as_str).and_then(|n| n.rsplit_once('.')).map_or(if kind == "audio" { "mp3" } else { "mp4" }, |(_, e)| e);
        let mut f = file_format("original", src, &ext.to_ascii_lowercase());
        f.filesize = v.pointer("/source/size").and_then(|s| s.as_str().and_then(|s| s.parse().ok()).or(s.as_u64()));
        f.height = v.pointer("/video/height").and_then(Value::as_u64).map(|h| h as u32);
        f
    };
    let mut format = format;
    format.headers.push(("Referer".into(), "https://odysee.com/".into()));
    Ok(Extracted::Media(Media {
        id: claim,
        title: v["title"].as_str().unwrap_or(c["name"].as_str().unwrap_or("Odysee")).to_string(),
        uploader: c.pointer("/signing_channel/value/title").or(c.pointer("/signing_channel/name")).and_then(Value::as_str).map(str::to_string),
        duration: v.pointer(&format!("/{kind}/duration")).and_then(Value::as_u64),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: v.pointer("/thumbnail/url").and_then(Value::as_str).map(str::to_string),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::lbry_uri;

    #[test]
    fn uris() {
        assert_eq!(lbry_uri("https://odysee.com/@Mantega:1/First-day-LBRY:1").as_deref(), Some("lbry://@Mantega#1/First-day-LBRY#1"));
        assert_eq!(lbry_uri("https://lbry.tv/$/embed/Steins-Gate-Opening/2ed6ab8a").as_deref(), Some("lbry://Steins-Gate-Opening:2ed6ab8a"));
        assert_eq!(lbry_uri("https://odysee.com/%C3%A9t%C3%A9:3").as_deref(), Some("lbry://été:3"));
        assert_eq!(lbry_uri("https://odysee.com/$/trending"), None);
    }
}
