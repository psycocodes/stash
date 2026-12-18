//! Facebook videos and reels without an account. The video page, requested with a browser's
//! navigation headers (without them Facebook answers 400), embeds Relay JSON with, per video id,
//! `videoDeliveryLegacyFields` (progressive HD/SD MP4s with audio and an inline DASH manifest of
//! single-file representations) and `playback_video` (size, length). Reel pages also carry
//! suggested reels, so the object is picked by the id in the link. Posts that need a login
//! redirect to the login form and are reported as such.
//!
//! Independent implementation; yt-dlp's `facebook.py` (Unlicense) was read for the URL shapes
//! and field names. Verified live on 2026-12-15 (yt-dlp itself fails here without TLS
//! impersonation).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "facebook";

pub fn matches(host: &str) -> bool {
    matches!(host, "facebook.com" | "www.facebook.com" | "m.facebook.com" | "web.facebook.com" | "mbasic.facebook.com" | "fb.watch" | "fb.com" | "www.fb.com")
}

/// Numeric video id from a reel, video, watch or video.php link.
pub fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    if let Some((_, v)) = u.query_pairs().find(|(k, _)| k == "v").filter(|(_, v)| v.chars().all(|c| c.is_ascii_digit())) {
        return Some(v.into_owned());
    }
    let c = Regex::new(r"^/(?:reel/|(?:[^/]+/)?videos/(?:[^/]+/)?|watch/live/\?v=)?(\d{6,})/?$").unwrap().captures(u.path())?;
    Some(c[1].to_string())
}

pub const PAGE_HEADERS: &[(&str, &str)] = &[
    ("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"),
    ("Accept-Language", "en-US,en;q=0.9"),
    ("Sec-Fetch-Dest", "document"),
    ("Sec-Fetch-Mode", "navigate"),
    ("Sec-Fetch-Site", "none"),
    ("Sec-Fetch-User", "?1"),
    ("Upgrade-Insecure-Requests", "1"),
];

/// The first object in `v` whose "id" is `id` and that has `key`.
fn find_obj<'a>(v: &'a Value, id: &str, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => {
            if m.get("id").and_then(Value::as_str) == Some(id) && m.contains_key(key) {
                return Some(v);
            }
            m.values().find_map(|x| find_obj(x, id, key))
        }
        Value::Array(a) => a.iter().find_map(|x| find_obj(x, id, key)),
        _ => None,
    }
}

fn meta(html: &str, prop: &str) -> Option<String> {
    Regex::new(&format!(r#"<meta property="{prop}" content="([^"]*)""#)).unwrap().captures(html).map(|c| ytdlp_utils::unescape_html(&c[1]))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let mut url = url.to_string();
    let mut id = video_id(&url);
    if id.is_none() {
        // fb.watch/<code>, /share/r/<code>, /share/v/<code>: follow the redirect to the video.
        url = http.open(&url, &[], Some((0, Some(0))))?.final_url;
        id = video_id(&url);
    }
    let id = id.ok_or("Unsupported Facebook link: expected a video, reel or watch link")?;
    let page_url = if url.contains("/reel/") { format!("https://www.facebook.com/reel/{id}") } else { format!("https://www.facebook.com/watch/?v={id}") };
    let page = http.get(&page_url, PAGE_HEADERS)?;
    if page.final_url.contains("/login") {
        return Err("Facebook requires a login for this video".into());
    }
    if page.status >= 400 {
        return Err(format!("Facebook answered HTTP {} for this video", page.status));
    }
    let scripts: Vec<Value> = Regex::new(r#"(?s)<script type="application/json"[^>]*>(.*?)</script>"#)
        .unwrap()
        .captures_iter(&page.body)
        .filter(|c| c[1].contains(&format!("\"{id}\"")))
        .filter_map(|c| serde_json::from_str(&c[1]).ok())
        .collect();
    let delivery = scripts.iter().find_map(|j| find_obj(j, &id, "browser_native_hd_url").or_else(|| find_obj(j, &id, "dash_manifest_xml_string")));
    let Some(d) = delivery else {
        return Err("Facebook's page has no playable video for this link (it may need a login, or be private or removed)".into());
    };
    let playback = scripts.iter().find_map(|j| find_obj(j, &id, "length_in_second"));
    let height = playback.and_then(|p| p["height"].as_u64()).map(|h| h as u32);
    let mut formats: Vec<Format> = Vec::new();
    for (key, fid, h) in [("browser_native_hd_url", "hd", height), ("browser_native_sd_url", "sd", None)] {
        if let Some(u) = d[key].as_str().filter(|u| !u.is_empty()) {
            let mut f = file_format(fid, u, "mp4");
            f.vcodec = Some("avc1".into());
            f.acodec = Some("mp4a".into());
            f.height = h;
            formats.push(f);
        }
    }
    if let Some(m) = d["dash_manifest_xml_string"].as_str() {
        formats.extend(crate::dash::base_url_formats(m, "https://www.facebook.com/"));
    }
    if formats.is_empty() {
        return Err("Facebook listed this video without any stream".into());
    }
    // og:title reads "9.9K views · 339 reactions | <text>"; keep the text.
    let title = meta(&page.body, "og:title").map(|t| t.split_once(" | ").map_or(t.clone(), |(_, r)| r.to_string())).filter(|t| !t.is_empty());
    let title = title.map(|t| if t.chars().count() > 100 { format!("{}...", t.chars().take(97).collect::<String>()) } else { t });
    let uploader = meta(&page.body, "og:url")
        .and_then(|u| url::Url::parse(&u).ok())
        .and_then(|u| u.path_segments().and_then(|mut s| s.next().map(str::to_string)))
        .filter(|s| !matches!(s.as_str(), "reel" | "watch" | "video.php" | ""));
    // Reels carry length_in_second; /videos/ pages only playable_duration_in_ms.
    let duration = playback
        .and_then(|p| p["length_in_second"].as_f64())
        .or_else(|| scripts.iter().find_map(|j| find_obj(j, &id, "playable_duration_in_ms")).and_then(|p| p["playable_duration_in_ms"].as_f64()).map(|ms| ms / 1000.0))
        .map(|s| s.round() as u64);
    Ok(Extracted::Media(Media {
        title: title.unwrap_or_else(|| format!("Facebook video {id}")),
        id,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url: url,
        thumbnail: meta(&page.body, "og:image"),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids() {
        let v = |u: &str| super::video_id(u);
        assert_eq!(v("https://www.facebook.com/reel/1195289147628387").as_deref(), Some("1195289147628387"));
        assert_eq!(v("https://www.facebook.com/radiokicksfm/videos/3676516585958356/").as_deref(), Some("3676516585958356"));
        assert_eq!(v("https://www.facebook.com/watch/?v=274175099429670").as_deref(), Some("274175099429670"));
        assert_eq!(v("https://www.facebook.com/video.php?v=637842556329505&fref=nf").as_deref(), Some("637842556329505"));
        assert_eq!(v("https://www.facebook.com/beastcamptraining/videos/some-title/1491046195556859/").as_deref(), Some("1491046195556859"));
        assert_eq!(v("https://fb.watch/abc123/"), None);
    }
}
