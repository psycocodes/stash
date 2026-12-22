//! OK.ru videos (`ok.ru/video/<id>`, `/videoembed/<id>`, `/web-api/video/moviePlayer/<id>`): the
//! page's player options (a `data-options` attribute of escaped JSON) hold the metadata. Playable
//! sources are the progressive `videos` list and the HLS `hlsManifestUrl`. Live streams are
//! refused; videos behind an external player are handed to the engine's extractor for the site
//! that hosts them.
//!
//! Independent implementation; yt-dlp's `odnoklassniki.py` (Unlicense) was read for the page
//! structure. Verified live on 2026-12-15: the page of a public video (ok.ru/video/20079905452)
//! carries the player options with metadata, progressive and HLS URLs.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "okru";

static VIDEO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:videoembed|video|live|web-api/video/moviePlayer)/([\d-]+)/?$").unwrap());
static OPTIONS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"data-options="(\{[^"]*\})""#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "ok.ru" | "www.ok.ru" | "odnoklassniki.ru" | "www.odnoklassniki.ru")
}

fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    VIDEO.captures(u.path()).map(|c| c[1].to_string())
}

/// The first `data-options` JSON that carries `flashvars`, i.e. the player.
fn player_options(html: &str) -> Option<Value> {
    OPTIONS.captures_iter(html).find_map(|c| {
        serde_json::from_str::<Value>(&ytdlp_utils::unescape_html(&c[1])).ok().filter(|v| v.get("flashvars").is_some())
    })
}

/// The page on another site that an external-player video points at (yt-dlp's `contentId`, or the
/// original link). Only http(s) links that the engine has an extractor for qualify, and never
/// OK.ru itself, so the handoff cannot loop.
fn external_url(meta: &Value) -> Option<String> {
    let movie = &meta["movie"];
    let mut urls = Vec::new();
    let content = movie["contentId"].as_str().unwrap_or_default();
    if meta["provider"].as_str() == Some("USER_YOUTUBE") && content.len() == 11 && content.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        urls.push(format!("https://www.youtube.com/watch?v={content}"));
    }
    urls.extend(movie["contentId"].as_str().map(str::to_string));
    urls.extend(movie["originalUrl"].as_str().map(str::to_string));
    urls.into_iter().find(|u| {
        url::Url::parse(u).is_ok_and(|p| matches!(p.scheme(), "http" | "https") && !matches(p.host_str().unwrap_or("")))
    })
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported OK.ru link: expected a video page (ok.ru/video/<id>)")?;
    let page = http.get(&format!("https://ok.ru/video/{id}"), &[])?;
    // Every few visits this page sends a new visitor through VK's sign-in and ends on a page without a
    // player (3 of 20 requests on 2026-12-22); the embed page has the same player and never did.
    let player = match player_options(&page.body) {
        Some(p) => Some(p),
        None => player_options(&http.get(&format!("https://ok.ru/videoembed/{id}"), &[])?.body),
    };
    let player = player.ok_or("OK.ru gave no player for this video (it may be private, removed or restricted)")?;
    let flashvars = &player["flashvars"];
    // Embedded players keep the metadata behind `metadataUrl` instead of inline.
    let meta = if flashvars["metadata"].is_object() {
        flashvars["metadata"].clone()
    } else {
        let u = flashvars["metadataUrl"].as_str().ok_or("OK.ru gave no metadata for this video")?;
        let body = http.post(u, &[("Content-Type", "application/x-www-form-urlencoded")], "")?;
        serde_json::from_str(&body.body).map_err(|_| format!("OK.ru answered HTTP {} without metadata", body.status))?
    };
    let movie = &meta["movie"];
    if player["isExternalPlayer"].as_bool() == Some(true) {
        let u = external_url(&meta).ok_or("This OK.ru video plays in an external player; open it on that site")?;
        return super::extract(http, &u, opts);
    }
    if movie["isLive"].as_bool() == Some(true) {
        return Err("OK.ru live streams are not supported".into());
    }
    let mut formats: Vec<Format> = meta["videos"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| {
            let name = v["name"].as_str().unwrap_or("mp4");
            let mut f = file_format(name, v["url"].as_str()?, "mp4");
            // OK.ru names its renditions instead of giving heights.
            f.height = match name {
                "mobile" => Some(144),
                "lowest" => Some(240),
                "low" => Some(360),
                "sd" => Some(480),
                "hd" => Some(720),
                "full" => Some(1080),
                "quad" => Some(1440),
                "ultra" => Some(2160),
                _ => None,
            };
            Some(f)
        })
        .collect();
    if let Some(m3u8) = meta["hlsManifestUrl"].as_str().filter(|s| !s.is_empty()) {
        formats.push(hls_format(m3u8));
    }
    if formats.is_empty() {
        return Err("OK.ru gave no playable stream (the video may be paid, private or removed)".into());
    }
    let subtitles = movie["subtitleTracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let lang = s["language"].as_str().unwrap_or("en");
            Some(Subtitle { lang: lang.into(), name: lang.into(), url: s["url"].as_str()?.into(), ext: "vtt".into(), auto: false })
        })
        .collect();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: movie["title"].as_str().unwrap_or(id.as_str()).to_string(),
        uploader: meta.pointer("/author/name").and_then(Value::as_str).map(str::to_string),
        duration: movie["duration"].as_u64().or_else(|| movie["duration"].as_str()?.parse().ok()),
        extractor: NAME.into(),
        webpage_url: format!("https://ok.ru/video/{id}"),
        thumbnail: movie["poster"].as_str().map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{external_url, video_id};
    use serde_json::json;

    #[test]
    fn external_links() {
        // The live page of ok.ru/video/1484130554189 (provider OPEN_GRAPH, hosted on Coub).
        let coub = json!({"provider": "OPEN_GRAPH", "movie": {"contentId": "https://coub.com/embed/1keok9?autoplay=true", "originalUrl": "https://coub.com/view/1keok9"}});
        assert_eq!(external_url(&coub).as_deref(), Some("https://coub.com/embed/1keok9?autoplay=true"));
        let yt_id = json!({"provider": "USER_YOUTUBE", "movie": {"contentId": "dQw4w9WgXcQ"}});
        assert_eq!(external_url(&yt_id).as_deref(), Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ"));
        let only_original = json!({"movie": {"contentId": "", "originalUrl": "https://coub.com/view/1keok9"}});
        assert_eq!(external_url(&only_original).as_deref(), Some("https://coub.com/view/1keok9"));
        assert_eq!(external_url(&json!({"movie": {"contentId": "https://ok.ru/video/1"}})), None);
        // Any other host goes to its extractor (the generic one at worst).
        assert_eq!(external_url(&json!({"movie": {"contentId": "https://example.com/x.mp4"}})).as_deref(), Some("https://example.com/x.mp4"));
        assert_eq!(external_url(&json!({"movie": {"contentId": "javascript:alert(1)"}})), None);
    }

    #[test]
    fn ids() {
        assert_eq!(video_id("https://ok.ru/video/20079905452").as_deref(), Some("20079905452"));
        assert_eq!(video_id("https://ok.ru/video/63567059965189-0?fromTime=5").as_deref(), Some("63567059965189-0"));
        assert_eq!(video_id("https://ok.ru/videoembed/9178551814752").as_deref(), Some("9178551814752"));
        assert_eq!(video_id("https://ok.ru/web-api/video/moviePlayer/20079905452").as_deref(), Some("20079905452"));
        assert_eq!(video_id("https://ok.ru/group/123456/topic/789"), None);
    }
}
