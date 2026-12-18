//! BitChute videos (`bitchute.com/video/<id>/`, `/embed/<id>/`): the playable URL comes from the
//! API's `video/media` call (an MP4, or an HLS playlist), metadata from `video`. Channel and
//! playlist pages, torrent links and live streams are not supported.
//!
//! Independent implementation; yt-dlp's `bitchute.py` (Unlicense) was read for the endpoints.
//! Verified live on 2026-12-15: `video/media` and `video` answered for a public test video.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

pub const NAME: &str = "bitchute";

const ACCEPT_JSON: &[(&str, &str)] = &[("Accept", "application/json")];

static VIDEO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:video|embed)/([A-Za-z0-9_-]+)/?$").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "bitchute.com" | "www.bitchute.com" | "old.bitchute.com")
}

fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    VIDEO.captures(u.path()).map(|c| c[1].to_string())
}

fn call(http: &Http, endpoint: &str, id: &str) -> Result<Value, String> {
    http.post_json(&format!("https://api.bitchute.com/api/beta/{endpoint}"), ACCEPT_JSON, &json!({ "video_id": id }))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported BitChute link: expected a video page (bitchute.com/video/<id>/)")?;
    let media = call(http, "video/media", &id)?;
    let src = media["media_url"].as_str().filter(|s| !s.is_empty()).ok_or("BitChute gave no media URL for this video")?;
    let format = if ytdlp_utils::determine_ext(src, "") == "m3u8" { hls_format(src) } else { file_format("mp4", src, "mp4") };
    // Metadata is optional, as in yt-dlp: the file still downloads without it.
    let info = call(http, "video", &id).unwrap_or(Value::Null);
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: info["video_name"].as_str().unwrap_or(id.as_str()).to_string(),
        uploader: info.pointer("/channel/channel_name").and_then(Value::as_str).map(str::to_string),
        duration: info["duration"].as_str().and_then(ytdlp_utils::parse_duration).map(|d| d as u64),
        extractor: NAME.into(),
        webpage_url: format!("https://www.bitchute.com/video/{id}/"),
        thumbnail: info["thumbnail_url"].as_str().map(str::to_string),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::video_id;

    #[test]
    fn ids() {
        assert_eq!(video_id("https://www.bitchute.com/video/UGlrF9o9b-Q/").as_deref(), Some("UGlrF9o9b-Q"));
        assert_eq!(video_id("https://old.bitchute.com/embed/lbb5G1hjPhw").as_deref(), Some("lbb5G1hjPhw"));
        assert_eq!(video_id("https://www.bitchute.com/channel/bitchute/"), None);
        assert_eq!(video_id("https://www.bitchute.com/playlist/wV9Imujxasw9/"), None);
    }
}
