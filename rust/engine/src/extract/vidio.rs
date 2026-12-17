//! Vidio free videos (`vidio.com/watch/<id>-<slug>` and `vidio.com/embed/<id>-<slug>`). The public
//! API returns the video and its HLS master once it is given an API key; the key is the anonymous
//! one the site hands every visitor from `/auth`, fetched per call and never stored. Premier and
//! other paid videos are refused, and no login is used.
//!
//! Independent implementation; yt-dlp's `vidio.py` (Unlicense) was read for the auth step, the API
//! headers, the HLS field and the premium check. Verified live on 2026-12-15 with the free video
//! `embed/7115874`: the API answered `is_premium: false` with `clips[0].hls_url`, and that master
//! (three renditions, 360p up) was served without the key. The yt-dlp test video `165683` still
//! has metadata, but its HLS URL answers 404, so this file cannot download it.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;

pub const NAME: &str = "vidio";

const API: &str = "https://api.vidio.com/videos";

pub fn matches(host: &str) -> bool {
    matches!(host, "vidio.com" | "www.vidio.com")
}

/// The numeric id from `/watch/<id>-<slug>` or `/embed/<id>-<slug>`.
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let path: Vec<&str> = u.path_segments()?.collect();
    let slug = match path.as_slice() {
        ["watch" | "embed", slug] => *slug,
        _ => return None,
    };
    let id = slug.split('-').next()?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

/// The anonymous API key the site issues to every visitor. Fetched on each call, not stored.
fn api_key(http: &Http) -> Result<String, String> {
    let page = http.post("https://www.vidio.com/auth", &[], "")?;
    serde_json::from_str::<Value>(&page.body)
        .ok()
        .and_then(|v| v["api_key"].as_str().map(str::to_string))
        .ok_or_else(|| "Vidio gave no API key".into())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported Vidio link: expected a video (vidio.com/watch/<id>-<slug>)")?;
    let key = api_key(http)?;
    let data = http
        .get_json(&format!("{API}/{id}"), &[("Content-Type", "application/vnd.api+json"), ("X-API-KEY", key.as_str())])
        .map_err(|e| format!("This Vidio video could not be loaded: {e}"))?;
    let v = &data["videos"][0];
    if v.is_null() {
        return Err("This Vidio video was not found".into());
    }
    if v["is_premium"].as_bool().unwrap_or(false) {
        return Err("This Vidio video is premium (paid or subscribers only); only free videos are supported".into());
    }
    let hls = data["clips"][0]["hls_url"].as_str().ok_or("This Vidio video has no playable stream")?;
    let mut format = hls_format(hls);
    format.headers.push(("Referer".into(), "https://www.vidio.com/".into()));
    Ok(Extracted::Media(Media {
        id,
        title: v["title"].as_str().unwrap_or("Vidio video").trim().to_string(),
        uploader: data["users"][0]["name"].as_str().map(str::to_string),
        duration: v["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: v["image_url_medium"].as_str().map(str::to_string),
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
        assert_eq!(video_id("https://www.vidio.com/watch/165683-dj_ambred-booyah-live-2015").as_deref(), Some("165683"));
        assert_eq!(video_id("https://www.vidio.com/embed/7115874-fakta-temuan-suspek-cacar-monyet-di-jawa-tengah").as_deref(), Some("7115874"));
        assert_eq!(video_id("https://www.vidio.com/premier/2885/badai-pasti-berlalu"), None);
        assert_eq!(video_id("https://www.vidio.com/watch/abc-slug"), None);
    }
}
