//! Aparat videos (`aparat.com/v/<id>`, `/video/video/embed/videohash/<id>`). The page is a client-side
//! app, but its public JSON API (`/api/fa/v1/video/video/show/videohash/<id>`) answers without a
//! session with the HLS master and the progressive MP4 links, both already carrying their own
//! signed token. Password-protected and removed videos fail.
//!
//! Independent implementation. yt-dlp's `aparat.py` (Unlicense) reads the page's `options` script
//! variable, which the redesigned site no longer has; only the idea of "HLS plus per-label MP4"
//! carries over. The API was read from the site's own network calls.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "aparat";

static HEIGHT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d{3,4})[pP]").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "aparat.com" | "www.aparat.com")
}

/// The video hash of `/v/<id>[/<slug>]` and `/video/video/embed/videohash/<id>/...` links.
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.collect();
    let id = match segs.as_slice() {
        ["v", id, ..] | ["video", "video", "embed", "videohash", id, ..] => *id,
        _ => return None,
    };
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric())).then(|| id.to_string())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported Aparat link: expected aparat.com/v/<id>")?;
    let page = http.get(&format!("https://www.aparat.com/api/fa/v1/video/video/show/videohash/{id}"), &[("Referer", "https://www.aparat.com/")])?;
    if page.status == 404 {
        return Err("Aparat has no video with this id (it may have been removed)".into());
    }
    if page.status >= 400 {
        return Err(format!("Aparat returned HTTP {} for this video", page.status));
    }
    let doc: Value = serde_json::from_str(&page.body).map_err(|e| format!("Aparat's API gave invalid JSON: {e}"))?;
    from_doc(&doc, &id, url)
}

fn from_doc(doc: &Value, id: &str, url: &str) -> Result<Extracted, String> {
    let a = &doc["data"]["attributes"];
    if !a.is_object() {
        return Err("Aparat has no video with this id (it may have been removed)".into());
    }
    if a["deleted"] == "yes" {
        return Err("This Aparat video has been removed".into());
    }
    if a["video_pass"].as_str().is_some_and(|p| !p.is_empty()) {
        return Err("This Aparat video is password-protected".into());
    }
    let https = |u: &str| u.starts_with("https://");
    let mut formats: Vec<Format> = Vec::new();
    if let Some(h) = a["hls"]["link"].as_str().filter(|u| https(u) && a["hls"]["enable"] != false) {
        formats.push(hls_format(h));
    }
    for item in a["file_link_all"].as_array().into_iter().flatten() {
        let label = item["profile"].as_str().unwrap_or("");
        for u in item["urls"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|u| https(u)) {
            let mut f = file_format(&format!("http-{}", if label.is_empty() { "mp4" } else { label }), u, "mp4");
            f.height = HEIGHT.captures(label).and_then(|c| c[1].parse().ok());
            formats.push(f);
        }
    }
    if formats.is_empty() {
        return Err("This Aparat video has no playable stream".into());
    }
    let s = |k: &str| a[k].as_str().map(str::trim).filter(|s| !s.is_empty());
    let uploader = doc["included"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|i| i["type"] == "channel")
        .and_then(|c| c["attributes"]["displayName"].as_str().or(c["attributes"]["name"].as_str()))
        .or_else(|| s("owner_username"))
        .map(str::to_string);
    Ok(Extracted::Media(Media {
        id: id.into(),
        title: s("title").or_else(|| s("meta_title")).unwrap_or(id).into(),
        uploader,
        duration: a["duration"].as_str().and_then(|d| d.parse::<u64>().ok()).or(a["duration"].as_u64()),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: s("big_poster").map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;
    use serde_json::json;

    #[test]
    fn ids() {
        assert!(matches("www.aparat.com") && matches("aparat.com") && !matches("aparat.example.com"));
        assert_eq!(video_id("http://www.aparat.com/v/wP8On").as_deref(), Some("wP8On"));
        assert_eq!(video_id("https://www.aparat.com/v/8dflw/").as_deref(), Some("8dflw"));
        assert_eq!(video_id("https://www.aparat.com/v/wP8On/some-slug?playlist=1").as_deref(), Some("wP8On"));
        assert_eq!(video_id("https://www.aparat.com/video/video/embed/videohash/wP8On/vt/frame").as_deref(), Some("wP8On"));
        assert_eq!(video_id("https://www.aparat.com/thezoomit"), None);
        assert_eq!(video_id("https://www.aparat.com/v/"), None);
    }

    /// Trimmed from the API's answer for `wP8On` (2026-12-16); tokens shortened.
    fn doc() -> Value {
        json!({"data": {"type": "VideoShow", "id": "878887", "attributes": {
            "title": "تیم گلکسی 11 - زومیت", "uid": "wP8On", "duration": "231", "deleted": "no", "video_pass": "",
            "big_poster": "https://static.cdn.asset.aparat.com/avt/878887-6384-l__6384.jpg?width=900",
            "owner_username": "thezoomit",
            "file_link_all": [{"text": "دانلود ویدیو", "size": "0 بایت", "profile": "", "urls": ["https://aspb3.asset.aparat.com/aparat-video/aa7a878887.mp4?wmsAuthSign=T"]}],
            "hls": {"enable": true, "link": "https://www.aparat.com/external/chelsea/manifest.m3u8?q=abc"}}},
            "included": [{"type": "channel", "id": "14084413", "attributes": {"username": "thezoomit", "name": "وبسایت زومیت", "displayName": "وبسایت زومیت"}}]})
    }

    #[test]
    fn formats_and_metadata() {
        let Extracted::Media(m) = from_doc(&doc(), "wP8On", "u").unwrap() else { panic!() };
        assert_eq!((m.title.as_str(), m.duration, m.uploader.as_deref()), ("تیم گلکسی 11 - زومیت", Some(231), Some("وبسایت زومیت")));
        assert_eq!(m.formats.len(), 2);
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert_eq!((m.formats[1].protocol, m.formats[1].ext.as_str()), (Protocol::Https, "mp4"));
        assert!(m.thumbnail.unwrap().contains("878887"));
    }

    #[test]
    fn labelled_mp4_gets_height() {
        let mut d = doc();
        d["data"]["attributes"]["file_link_all"] = json!([{"profile": "720p", "urls": ["https://x/y.mp4"]}, {"profile": "240p", "urls": ["http://insecure/z.mp4"]}]);
        d["data"]["attributes"]["hls"]["enable"] = json!(false);
        let Extracted::Media(m) = from_doc(&d, "id", "u").unwrap() else { panic!() };
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].height, Some(720));
    }

    #[test]
    fn unavailable() {
        assert!(from_doc(&json!({"data": [], "meta": {"status": 404}}), "x", "u").is_err());
        let mut d = doc();
        d["data"]["attributes"]["video_pass"] = json!("secret");
        assert!(from_doc(&d, "x", "u").unwrap_err().contains("password"));
        let mut d = doc();
        d["data"]["attributes"]["deleted"] = json!("yes");
        assert!(from_doc(&d, "x", "u").is_err());
        let mut d = doc();
        d["data"]["attributes"]["hls"]["enable"] = json!(false);
        d["data"]["attributes"]["file_link_all"] = json!([]);
        assert!(from_doc(&d, "x", "u").unwrap_err().contains("no playable"));
    }
}
