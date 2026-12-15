//! OK.ru videos (`ok.ru/video/<id>`, `/videoembed/<id>`, `/web-api/video/moviePlayer/<id>`): the
//! page's player options (a `data-options` attribute of escaped JSON) hold the metadata. Playable
//! sources are the progressive `videos` list and the HLS `hlsManifestUrl`. Live streams and
//! videos behind an external player are refused.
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

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported OK.ru link: expected a video page (ok.ru/video/<id>)")?;
    let page = http.get(&format!("https://ok.ru/video/{id}"), &[])?;
    let player = player_options(&page.body).ok_or("OK.ru gave no player for this video (it may be private, removed or restricted)")?;
    if player["isExternalPlayer"].as_bool() == Some(true) {
        return Err("This OK.ru video plays in an external player; open it on that site".into());
    }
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
        filename: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::video_id;

    #[test]
    fn ids() {
        assert_eq!(video_id("https://ok.ru/video/20079905452").as_deref(), Some("20079905452"));
        assert_eq!(video_id("https://ok.ru/video/63567059965189-0?fromTime=5").as_deref(), Some("63567059965189-0"));
        assert_eq!(video_id("https://ok.ru/videoembed/9178551814752").as_deref(), Some("9178551814752"));
        assert_eq!(video_id("https://ok.ru/web-api/video/moviePlayer/20079905452").as_deref(), Some("20079905452"));
        assert_eq!(video_id("https://ok.ru/group/123456/topic/789"), None);
    }
}
