//! PeerTube videos on any instance (/videos/watch/<id>, /w/<id>, /videos/embed/<id>) through the
//! instance's public REST API. Links on hosts that turn out not to be PeerTube fall back to the
//! generic extractor.
//!
//! Independent implementation; yt-dlp's `peertube.py` (Unlicense) was read for the API shape.
//! Verified live on 2026-12-15 (framatube.org). Private and password-protected videos fail.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "peertube";

/// Video id from a PeerTube watch/embed path, whatever the host.
pub fn video_id(url: &str) -> Option<String> {
    static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:videos/(?:watch|embed)|w|api/v\d/videos)/([0-9a-zA-Z-]{20,36})/?$").unwrap());
    let u = url::Url::parse(url).ok()?;
    PATH.captures(u.path()).map(|c| c[1].to_string())
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let u = url::Url::parse(url).map_err(|e| e.to_string())?;
    let id = video_id(url).ok_or("Unsupported PeerTube link")?;
    let origin = u.origin().ascii_serialization();
    let d = match http.get_json(&format!("{origin}/api/v1/videos/{id}"), &[]) {
        Ok(d) if d["uuid"].is_string() => d,
        _ => return super::generic::extract(http, url, opts, 0),
    };
    if d["isLive"].as_bool() == Some(true) {
        return Err("PeerTube live streams are not supported".into());
    }
    let abs = |p: &str| if p.starts_with("http") { p.to_string() } else { format!("{origin}{p}") };
    let mut formats: Vec<Format> = Vec::new();
    fn add_files(formats: &mut Vec<Format>, files: &Value) {
        for f in files.as_array().into_iter().flatten() {
            // Newer instances split audio and video into separate files; those need merging, so skip them.
            if f["hasAudio"].as_bool() == Some(false) || f["hasVideo"].as_bool() == Some(false) {
                continue;
            }
            let Some(src) = f["fileUrl"].as_str() else { continue };
            let height = f.pointer("/resolution/id").and_then(Value::as_u64).map(|h| h as u32);
            let mut fmt = file_format(&format!("{}p", height.unwrap_or(0)), src, &ytdlp_utils::determine_ext(src, "mp4"));
            if height == Some(0) {
                // PeerTube labels the audio-only rendition as resolution 0.
                fmt.vcodec = None;
            }
            fmt.height = height.filter(|&h| h > 0);
            fmt.fps = f["fps"].as_u64().map(|v| v as u32).filter(|&v| v > 0);
            fmt.filesize = f["size"].as_u64();
            formats.push(fmt);
        }
    }
    add_files(&mut formats, &d["files"]);
    for p in d["streamingPlaylists"].as_array().into_iter().flatten() {
        add_files(&mut formats, &p["files"]);
        if let Some(m) = p["playlistUrl"].as_str() {
            formats.push(hls_format(m));
        }
    }
    if formats.is_empty() {
        return Err("This PeerTube video has no public files".into());
    }
    let subtitles = http
        .get_json(&format!("{origin}/api/v1/videos/{id}/captions"), &[])
        .ok()
        .and_then(|c| c["data"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|c| {
            let src = c["fileUrl"].as_str().or(c["captionPath"].as_str())?;
            Some(Subtitle {
                lang: c.pointer("/language/id")?.as_str()?.to_string(),
                name: c.pointer("/language/label").and_then(Value::as_str).unwrap_or("").to_string(),
                url: abs(src),
                ext: "vtt".into(),
                auto: c["automaticallyGenerated"].as_bool().unwrap_or(false),
            })
        })
        .collect();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: d["name"].as_str().unwrap_or("PeerTube video").to_string(),
        uploader: d.pointer("/channel/displayName").or(d.pointer("/account/displayName")).and_then(Value::as_str).map(str::to_string),
        duration: d["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: d["thumbnailPath"].as_str().map(abs),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids() {
        assert_eq!(
            super::video_id("https://framatube.org/videos/watch/9c9de5e8-0a1e-484a-b099-e80766180a6d").as_deref(),
            Some("9c9de5e8-0a1e-484a-b099-e80766180a6d")
        );
        assert_eq!(super::video_id("https://peertube2.cpy.re/w/kkGMgK9ZtnKfYAgnEtQxbv").as_deref(), Some("kkGMgK9ZtnKfYAgnEtQxbv"));
        assert_eq!(super::video_id("https://example.com/w/short"), None);
        assert_eq!(super::video_id("https://framatube.org/api/v1/videos/kkGMgK9ZtnKfYAgnEtQxbv").as_deref(), Some("kkGMgK9ZtnKfYAgnEtQxbv"));
    }
}
