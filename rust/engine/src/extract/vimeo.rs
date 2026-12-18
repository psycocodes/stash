//! Vimeo public videos through the player config JSON (no login).
//!
//! Independent implementation; yt-dlp's `vimeo.py` (Unlicense) was read for the config endpoint.
//! Verified live on 2026-12-15. Private, password-protected and paid (OTT) videos are not supported.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "vimeo";

pub fn matches(host: &str) -> bool {
    matches!(host.trim_start_matches("www."), "vimeo.com" | "player.vimeo.com")
}

/// `(video id, unlisted hash)` from vimeo.com/<id>[/<hash>] or player.vimeo.com/video/<id>?h=<hash>.
pub fn video_id(url: &str) -> Option<(String, Option<String>)> {
    let c = Regex::new(r"vimeo\.com/(?:.*?/)?(?:video/|moogaloop\.swf\?clip_id=)?(\d+)(?:/([0-9a-f]{6,}))?(?:.*[?&]h=([0-9a-f]+))?").unwrap().captures(url)?;
    Some((c[1].to_string(), c.get(2).or(c.get(3)).map(|m| m.as_str().to_string())))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, hash) = video_id(url).ok_or("Unsupported Vimeo link: expected vimeo.com/<number>")?;
    let mut cfg_url = format!("https://player.vimeo.com/video/{id}/config");
    if let Some(h) = &hash {
        cfg_url.push_str(&format!("?h={h}"));
    }
    let d = http.get_json(&cfg_url, &[("Referer", "https://vimeo.com/")])?;
    if let Some(msg) = d["message"].as_str() {
        return Err(format!("Vimeo says: {msg}"));
    }
    // Vimeo now serves many logged-out plays only with DRM (Widevine/FairPlay/PlayReady); those cannot be downloaded.
    if d.pointer("/request/drm/cdms").is_some_and(Value::is_object) {
        return Err("Vimeo only streams this video with DRM protection, so it can't be downloaded".into());
    }
    let hls = &d["request"]["files"]["hls"];
    let cdn = hls["default_cdn"].as_str().unwrap_or("");
    let master = hls["cdns"][cdn]["url"]
        .as_str()
        .or_else(|| hls["cdns"].as_object().and_then(|o| o.values().find_map(|c| c["url"].as_str())))
        .ok_or("No Vimeo stream: the video may be private or need a login")?;
    let v = &d["video"];
    let subtitles = d["request"]["text_tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let u = t["url"].as_str()?;
            let url = if u.starts_with('/') { format!("https://vimeo.com{u}") } else { u.to_string() };
            Some(Subtitle {
                lang: t["lang"].as_str().unwrap_or("und").to_string(),
                name: t["label"].as_str().unwrap_or("").to_string(),
                url,
                ext: "vtt".into(),
                auto: t["kind"].as_str() == Some("captions") && t["label"].as_str().is_some_and(|l| l.contains("auto")),
            })
        })
        .collect();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: v["title"].as_str().unwrap_or(&id).to_string(),
        uploader: v.pointer("/owner/name").and_then(Value::as_str).map(str::to_string),
        duration: v["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: v.pointer("/thumbs/base").and_then(Value::as_str).map(str::to_string),
        formats: vec![hls_format(master)],
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids() {
        assert_eq!(super::video_id("https://vimeo.com/76979871"), Some(("76979871".into(), None)));
        assert_eq!(super::video_id("http://vimeo.com/moogaloop.swf?clip_id=2539741"), Some(("2539741".into(), None)));
        assert_eq!(super::video_id("https://vimeo.com/123456/abcdef12"), Some(("123456".into(), Some("abcdef12".into()))));
        assert_eq!(super::video_id("https://player.vimeo.com/video/42?h=8272103f6e"), Some(("42".into(), Some("8272103f6e".into()))));
    }
}
