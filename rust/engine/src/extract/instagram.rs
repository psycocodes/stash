//! Instagram posts, reels and IGTV without an account. The post page (`/p/<code>`, requested
//! like a browser navigation) embeds the logged-out media object (`xig_polaris_media`) in its
//! Relay JSON: progressive MP4s (`video_versions`), an inline DASH manifest with the best
//! video and separate audio (plain files per representation), images and carousel items.
//! Carousels become playlists of `?img_index=N` links, one item each.
//!
//! Independent implementation; yt-dlp's `instagram.py` (Unlicense) was read for the page
//! shape, the shortcode alphabet and the title format. Verified live on 2026-12-15. Anonymous
//! access is rate-limited by Instagram: past the limit the page redirects to the login form,
//! which is reported, not worked around.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "instagram";

pub fn matches(host: &str) -> bool {
    matches!(host, "instagram.com" | "www.instagram.com" | "m.instagram.com")
}

/// Shortcode of a post, reel or IGTV link (also under a /<user>/ prefix).
pub fn shortcode(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let c = Regex::new(r"^(?:/[^/]+)?/(?:p|tv|reels?)/([A-Za-z0-9_-]+)").unwrap().captures(u.path())?;
    Some(c[1].to_string())
}

/// The first object under a `key` anywhere in `v`.
fn find<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| x.is_object()).or_else(|| m.values().find_map(|x| find(x, key))),
        Value::Array(a) => a.iter().find_map(|x| find(x, key)),
        _ => None,
    }
}

const PAGE_HEADERS: &[(&str, &str)] = &[
    ("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"),
    ("Accept-Language", "en-us,en;q=0.5"),
    ("Sec-Fetch-Mode", "navigate"),
];

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let mut url = url.to_string();
    if url::Url::parse(&url).is_ok_and(|u| u.path().starts_with("/share/")) {
        // Share links redirect to the post.
        url = http.open(&url, &[], Some((0, Some(0))))?.final_url;
    }
    let code = shortcode(&url).ok_or("Unsupported Instagram link: expected a post, reel or IGTV link")?;
    let index: Option<usize> = url::Url::parse(&url).ok().and_then(|u| u.query_pairs().find(|(k, _)| k == "img_index").and_then(|(_, v)| v.parse().ok()));
    let page = http.get(&format!("https://www.instagram.com/p/{code}"), PAGE_HEADERS)?;
    let path = url::Url::parse(&page.final_url).map(|u| u.path().to_string()).unwrap_or_default();
    if path.starts_with("/accounts/login") || path == "/" {
        return Err("Instagram sent the login page: anonymous viewing is rate-limited, try again later".into());
    }
    if page.status == 404 {
        return Err("This Instagram post does not exist or was removed".into());
    }
    let media = Regex::new(r#"(?s)<script type="application/json"[^>]*>(.*?)</script>"#)
        .unwrap()
        .captures_iter(&page.body)
        .filter(|c| c[1].contains("xig_polaris_media"))
        .find_map(|c| serde_json::from_str::<Value>(&c[1]).ok().and_then(|j| find(&j, "xig_polaris_media").cloned()))
        .ok_or("Instagram's page did not include the post (layout changed, or the post needs a login)")?;
    let p = media.get("if_not_gated_logged_out").filter(|p| p.is_object()).ok_or("This Instagram post is private or age-restricted (needs a login)")?;
    let user = p.pointer("/user/username").and_then(Value::as_str).map(str::to_string);
    let items: Vec<&Value> = p["carousel_media"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    if !items.is_empty() && index.is_none() {
        return Ok(Extracted::Playlist(Playlist {
            id: code.clone(),
            title: user.as_deref().map_or_else(|| format!("Instagram post {code}"), |u| format!("Post by {u}")),
            extractor: NAME.into(),
            entries: items
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    let is_video = item["video_versions"].as_array().is_some_and(|a| !a.is_empty());
                    PlaylistEntry {
                        url: format!("https://www.instagram.com/p/{code}/?img_index={}", i + 1),
                        title: None,
                        thumbnail: item.pointer("/image_versions2/candidates/0/url").and_then(Value::as_str).map(str::to_string),
                        duration: item["video_duration"].as_f64().map(|d| d.round() as u64),
                        kind: Some(if is_video { "video" } else { "photo" }.into()),
                    }
                })
                .collect(),
            thumbnail: None,
        }));
    }
    let item = match index {
        Some(n) if !items.is_empty() => *items.get(n.saturating_sub(1)).ok_or("This Instagram post has fewer items")?,
        _ => p,
    };
    let formats = item_formats(item);
    if formats.is_empty() {
        return Err("This Instagram post has no video or image".into());
    }
    let is_video = item["video_versions"].as_array().is_some_and(|a| !a.is_empty());
    let id = match index {
        Some(n) if !items.is_empty() => format!("{code}_{n}"),
        _ => code.clone(),
    };
    Ok(Extracted::Media(Media {
        title: user.as_deref().map_or_else(|| format!("Instagram {id}"), |u| format!("{} by {u}", if is_video { "Video" } else { "Photo" })),
        id,
        uploader: user,
        duration: item["video_duration"].as_f64().map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: format!("https://www.instagram.com/p/{code}/"),
        thumbnail: item.pointer("/image_versions2/candidates/0/url").and_then(Value::as_str).map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

/// Formats of one post or carousel item: DASH representations (best quality, video and audio
/// apart), progressive MP4s, or the largest image.
fn item_formats(item: &Value) -> Vec<Format> {
    let referer = vec![("Referer".to_string(), "https://www.instagram.com/".to_string())];
    let has_audio = item["has_audio"].as_bool() != Some(false);
    let mut formats: Vec<Format> = item["video_dash_manifest"].as_str().map(|m| crate::dash::base_url_formats(m, "https://www.instagram.com/")).unwrap_or_default();
    for (i, v) in item["video_versions"].as_array().into_iter().flatten().enumerate() {
        let Some(u) = v["url"].as_str() else { continue };
        let mut f = file_format(&format!("mp4-{}", v["type"].as_u64().unwrap_or(i as u64)), u, "mp4");
        f.vcodec = Some("avc1".into());
        f.acodec = has_audio.then(|| "mp4a".into());
        f.height = v["height"].as_u64().map(|h| h as u32);
        formats.push(f);
    }
    if formats.is_empty() {
        let best = item.pointer("/image_versions2/candidates").and_then(Value::as_array).and_then(|c| c.iter().max_by_key(|x| x["width"].as_u64().unwrap_or(0) * x["height"].as_u64().unwrap_or(0)));
        if let Some(u) = best.and_then(|b| b["url"].as_str()) {
            let ext = if u.contains(".webp") { "webp" } else { "jpg" };
            formats.push(file_format("image", u, ext));
        }
    }
    for f in &mut formats {
        f.headers = referer.clone();
    }
    formats
}

#[cfg(test)]
mod tests {
    #[test]
    fn codes() {
        let s = |u: &str| super::shortcode(u);
        assert_eq!(s("https://www.instagram.com/reel/Chunk8-jurw/").as_deref(), Some("Chunk8-jurw"));
        assert_eq!(s("https://instagram.com/p/aye83DjauH/?foo=bar#abc").as_deref(), Some("aye83DjauH"));
        assert_eq!(s("https://www.instagram.com/marvelskies.fc/reel/CWqAgUZgCku/").as_deref(), Some("CWqAgUZgCku"));
        assert_eq!(s("https://www.instagram.com/reels/CDUMkliABpa/").as_deref(), Some("CDUMkliABpa"));
        assert_eq!(s("https://www.instagram.com/instagram/"), None);
    }
}
