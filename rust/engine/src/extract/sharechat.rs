//! ShareChat and Moj (one company, two short-video apps): `sharechat.com/video/<id>`,
//! `sharechat.com/post/<id>` and `mojapp.in/@<user>/video/<id>`. Each page carries a schema.org
//! `VideoObject` whose `contentUrl` is the MP4 the page itself plays. Image posts carry an
//! `ImageObject` instead and fail with a "no video" error. No sign-in or cookies are used.
//!
//! Written from the live pages only; yt-dlp was not consulted. Verified live on 2026-12-15:
//! `sharechat.com/video/QyGnBvM` (12 s, MP4 `ftyp` header on a range fetch),
//! `mojapp.in/@himanshu_s01/video/804607391` (27 s, same shape) and `sharechat.com/post/QzzBlR4`
//! (an image post, rejected). Unverified: `/post/` links that hold a video, and whether Moj's
//! `contentUrl` is free of the Moj logo (only the page's own file is used, and no HLS is offered).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "sharechat";

static LD_JSON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<script[^>]*application/ld\+json[^>]*>(.*?)</script>"#).unwrap());
static MOJ_CAPTION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)^(.*?) - Uploaded by ").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "sharechat.com" | "www.sharechat.com" | "mojapp.in" | "www.mojapp.in")
}

/// The site label, the post or video id, and the uploader handle (Moj links carry it).
fn parse(url: &str) -> Option<(&'static str, String, Option<String>)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match (host.trim_start_matches("www."), segs.as_slice()) {
        ("sharechat.com", ["video" | "post", id]) if id.bytes().all(|b| b.is_ascii_alphanumeric()) => Some(("ShareChat", id.to_string(), None)),
        ("mojapp.in", [user, "video", id]) => {
            let handle = user.strip_prefix('@').filter(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.'))?;
            (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| ("Moj", id.to_string(), Some(handle.to_string())))
        }
        _ => None,
    }
}

/// The page's schema.org `VideoObject`, the only video description these pages carry.
fn video_object(html: &str) -> Option<Value> {
    LD_JSON.captures_iter(html).filter_map(|c| serde_json::from_str::<Value>(&c[1]).ok()).find(|v| v["@type"] == "VideoObject")
}

/// `thumbnailUrl` is a string on ShareChat and a list on Moj.
fn thumbnail(v: &Value) -> Option<String> {
    match &v["thumbnailUrl"] {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Array(a) => a.iter().find_map(|s| s.as_str().filter(|s| !s.is_empty())).map(str::to_string),
        _ => None,
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (site, id, handle) = parse(url).ok_or("Unsupported ShareChat/Moj link: expected sharechat.com/video/<id>, sharechat.com/post/<id> or mojapp.in/@<user>/video/<id>")?;
    let page = http.get(url, &[]).map_err(|e| format!("{site} could not be reached: {e}"))?;
    match page.status {
        200..=299 => {}
        404 | 410 => return Err(format!("This {site} post was not found; it may have been deleted or removed")),
        s => return Err(format!("{site} refused the page (HTTP {s}); its public pages may be blocked from this network")),
    }
    let v = video_object(&page.body).ok_or_else(|| format!("No video in this {site} link: it may be an image post, or private or removed"))?;
    let src = v["contentUrl"].as_str().filter(|s| s.starts_with("https://")).ok_or_else(|| format!("{site} gave no media URL for this post"))?;
    let name = v["name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    // Moj's `name` is the display name; its caption sits before " - Uploaded by ".
    let caption = v["description"].as_str().and_then(|d| MOJ_CAPTION.captures(d)).map(|c| c[1].trim().to_string()).filter(|c| !c.is_empty());
    let title = caption.filter(|_| handle.is_some()).or(name).unwrap_or_else(|| id.clone());
    let uploader = handle.or_else(|| v["author"]["name"].as_str().map(str::to_string));
    Ok(Extracted::Media(Media {
        id,
        title,
        uploader,
        duration: v["duration"].as_str().and_then(ytdlp_utils::parse_duration).map(|d| d as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: thumbnail(&v),
        formats: vec![file_format("mp4", src, "mp4")],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{matches, parse};

    #[test]
    fn links() {
        assert_eq!(parse("https://sharechat.com/video/QyGnBvM"), Some(("ShareChat", "QyGnBvM".into(), None)));
        assert_eq!(parse("https://www.sharechat.com/post/8VzKkBp/"), Some(("ShareChat", "8VzKkBp".into(), None)));
        assert_eq!(
            parse("https://mojapp.in/@himanshu_s01/video/804607391?referrer=embed"),
            Some(("Moj", "804607391".into(), Some("himanshu_s01".into())))
        );
        assert_eq!(parse("https://sharechat.com/profile/novax9"), None);
        assert_eq!(parse("https://sharechat.com/tag/diwali"), None);
        assert_eq!(parse("https://mojapp.in/@himanshu_s01"), None);
        assert_eq!(parse("https://mojapp.in/video/804607391"), None);
        assert_eq!(parse("https://mojapp.in/@a/video/12x"), None);
        assert_eq!(parse("https://mojapp.in/@/video/12"), None);
    }

    #[test]
    fn hosts() {
        assert!(matches("www.sharechat.com") && matches("mojapp.in"));
        assert!(!matches("sharechat.com.example.org"));
    }
}
