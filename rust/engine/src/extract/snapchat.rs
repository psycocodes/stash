//! Snapchat Spotlight videos (`snapchat.com/spotlight/<id>` and `snapchat.com/@<user>/spotlight/<id>`),
//! read from the page's schema.org `VideoObject` (JSON-LD): the MP4 address, title, upload time,
//! creator and size. Public story links and profiles are not handled.
//!
//! Independent implementation; yt-dlp's `snapchat.py` (Unlicense) was read for the Spotlight link
//! shape. Its Next.js-data path no longer matches the live page (its `/spotlight/<id>` test link
//! fails with "Unable to extract next.js data"), so this reads the JSON-LD instead. Verified live
//! on 2026-12-15: the `/@pradhani_143/spotlight/…` page and the `/spotlight/…` test link (which
//! redirects to `/@snapchat/spotlight/…`) each carry one VideoObject, and the MP4 answered 206
//! video/mp4 for a 1-byte range.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "snapchat";

static LD_JSON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<script type="application/ld\+json">(.*?)</script>"#).unwrap());
static ISO_DURATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^PT(?:(\d+)H)?(?:(\d+)M)?(?:(\d+(?:\.\d+)?)S)?$").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "snapchat.com" | "www.snapchat.com")
}

/// Spotlight id from `/spotlight/<id>` or `/@<user>/spotlight/<id>`.
pub fn spotlight_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let parts: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        ["spotlight", id] => Some((*id).to_string()),
        [user, "spotlight", id] if user.starts_with('@') => Some((*id).to_string()),
        _ => None,
    }
}

/// Whole seconds from an ISO 8601 duration such as `PT5S` or `PT1M2.5S` (the page rounds to seconds).
fn iso_seconds(d: &str) -> Option<u64> {
    let c = ISO_DURATION.captures(d)?;
    let part = |i: usize| c.get(i).map_or(0.0, |m| m.as_str().parse::<f64>().unwrap_or(0.0));
    Some((part(1) * 3600.0 + part(2) * 60.0 + part(3)).round() as u64)
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = spotlight_id(url).ok_or("Unsupported Snapchat link: expected a Spotlight video (snapchat.com/spotlight/<id>)")?;
    let page = http.get(url, &[("Accept-Language", "en-US,en;q=0.9")])?;
    if page.status >= 400 {
        return Err(format!("Snapchat says: HTTP {} for this Spotlight", page.status));
    }
    let video = LD_JSON
        .captures_iter(&page.body)
        .filter_map(|c| serde_json::from_str::<Value>(&c[1]).ok())
        .find(|v| v["@type"] == "VideoObject")
        .ok_or("This Snapchat link shows no video (it may be removed or not public)")?;
    let src = video["contentUrl"].as_str().ok_or("Snapchat gave no video file for this Spotlight")?;
    let mut format = file_format("original", src, "mp4");
    format.height = video["height"].as_u64().map(|h| h as u32);
    Ok(Extracted::Media(Media {
        id,
        title: video["name"].as_str().unwrap_or("Snapchat Spotlight").to_string(),
        uploader: video.pointer("/creator/alternateName").and_then(Value::as_str).map(str::to_string),
        duration: video["duration"].as_str().and_then(iso_seconds),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: video["thumbnailUrl"].as_str().map(str::to_string),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{iso_seconds, spotlight_id};

    #[test]
    fn links() {
        assert_eq!(spotlight_id("https://www.snapchat.com/spotlight/W7_abc").as_deref(), Some("W7_abc"));
        assert_eq!(spotlight_id("https://www.snapchat.com/@pradhani_143/spotlight/W7_abc?share=1").as_deref(), Some("W7_abc"));
        assert_eq!(spotlight_id("https://www.snapchat.com/add/someone"), None);
    }

    #[test]
    fn durations() {
        assert_eq!(iso_seconds("PT5S"), Some(5));
        assert_eq!(iso_seconds("PT1M2.5S"), Some(63));
        assert_eq!(iso_seconds("5 seconds"), None);
    }
}
