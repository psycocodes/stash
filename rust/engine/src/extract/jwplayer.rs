//! JW Player media by id (`cdn.jwplayer.com/v2/media/<id>`), the JSON behind JW Player embeds.
//! Accepts that URL, and `content.jwplatform.com/players/<id>-<player>.js` (the player script;
//! its first 8 characters are the media id). Formats: the HLS manifest and the MP4 renditions.
//!
//! Independent implementation; yt-dlp's `jwplatform.py` (Unlicense) was read for the URL shapes
//! and the embed regexes. Verified live on 2026-12-15 with yt-dlp's test media `nPripu9l`.
//! Not handled: WebM and audio-only sources, captions, signed or protected media (not tested).

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "jwplayer";

static PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^/(?:v2/media|players|manifests|feeds)/([a-zA-Z0-9]{8})").unwrap());
/// Player scripts and iframes; the 8-character id after `/players/` is the media id.
static SCRIPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<(?:script|iframe)[^>]+?src=\\?["']?(?:https?:)?//(?:content\.jwplatform|cdn\.jwplayer)\.com/players/([a-zA-Z0-9]{8})"#).unwrap()
});
/// Pages that embed by id only: `<div data-video-jw-id="<id>">`.
static DIV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div\b[^>]*\sdata-video-jw-id="([a-zA-Z0-9]{8})""#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "cdn.jwplayer.com" | "content.jwplatform.com")
}

/// Canonical `cdn.jwplayer.com/v2/media/<id>` URLs for the JW Player embeds on a page.
pub fn find_embeds(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for c in SCRIPT.captures_iter(html).chain(DIV.captures_iter(html)) {
        let url = format!("https://cdn.jwplayer.com/v2/media/{}", &c[1]);
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    if !matches(u.host_str()?) {
        return None;
    }
    PATH.captures(u.path()).map(|c| c[1].to_string())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or_else(|| {
        format!("Unsupported JW Player link: {url}. Use cdn.jwplayer.com/v2/media/<id> or content.jwplatform.com/players/<id>-<player>.js")
    })?;
    let v = http
        .get_json(&format!("https://cdn.jwplayer.com/v2/media/{id}"), &[("Accept", "application/json")])
        .map_err(|_| format!("JW Player has no media {id}, or it is private"))?;
    let item = &v["playlist"][0];
    if item.is_null() {
        return Err(format!("JW Player has no playable item for {id}"));
    }
    let formats: Vec<Format> = item["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let file = s["file"].as_str()?;
            match s["type"].as_str()? {
                "application/vnd.apple.mpegurl" => Some(hls_format(file)),
                "video/mp4" => {
                    let mut f = file_format(s["label"].as_str().unwrap_or("mp4"), file, "mp4");
                    f.height = s["height"].as_u64().map(|h| h as u32);
                    f.bitrate = s["bitrate"].as_u64();
                    Some(f)
                }
                _ => None,
            }
        })
        .collect();
    if formats.is_empty() {
        return Err(format!("JW Player has no MP4 or HLS file for {id}"));
    }
    // Caption tracks; JW serves them as WebVTT, SRT or TTML (`.xml`), kept in the form served.
    let subtitles = item["tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| matches!(t["kind"].as_str().map(str::to_ascii_lowercase).as_deref(), Some("captions" | "subtitles")))
        .filter_map(|t| {
            let file = t["file"].as_str().filter(|f| f.starts_with("https://"))?;
            let ext = match ytdlp_utils::determine_ext(file, "vtt").as_str() {
                "xml" | "dfxp" => "ttml".to_string(),
                e => e.to_string(),
            };
            let name = t["label"].as_str().unwrap_or("English").to_string();
            let lang = t["language"].as_str().map(str::to_string).unwrap_or_else(|| name.clone());
            Some(Subtitle { lang, name, url: file.into(), ext, auto: false })
        })
        .collect();
    let title = v["title"].as_str().map(str::trim).filter(|t| !t.is_empty()).unwrap_or(id.as_str()).to_string();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title,
        uploader: None,
        duration: item["duration"].as_f64().map(|d| d as u64),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: item["image"].as_str().map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{find_embeds, video_id};

    #[test]
    fn ids() {
        assert_eq!(video_id("https://cdn.jwplayer.com/v2/media/nPripu9l").as_deref(), Some("nPripu9l"));
        assert_eq!(video_id("https://content.jwplatform.com/players/nPripu9l-ALJ3XQCI.js").as_deref(), Some("nPripu9l"));
        assert_eq!(video_id("https://example.com/v2/media/nPripu9l"), None);
    }

    #[test]
    fn embeds() {
        let html = r#"<script src="https://content.jwplatform.com/players/nPripu9l-ALJ3XQCI.js"></script><div class="x" data-video-jw-id="abcdefgh"></div>"#;
        assert_eq!(find_embeds(html), vec!["https://cdn.jwplayer.com/v2/media/nPripu9l", "https://cdn.jwplayer.com/v2/media/abcdefgh"]);
    }
}
