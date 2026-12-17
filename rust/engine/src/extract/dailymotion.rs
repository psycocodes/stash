//! Dailymotion public videos through the player metadata JSON (no login).
//!
//! Independent implementation; yt-dlp's `dailymotion.py` (Unlicense) was read for the endpoint.
//! Verified live on 2026-12-15. Private, password-protected and geo-blocked videos fail.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "dailymotion";

pub fn matches(host: &str) -> bool {
    matches!(host.trim_start_matches("www.").trim_start_matches("geo."), "dailymotion.com" | "dai.ly")
}

pub fn video_id(url: &str) -> Option<String> {
    Regex::new(r"(?:dailymotion\.com/(?:embed/|swf/)?video/|dailymotion\.com/swf/|dai\.ly/|[?&]video=)([a-zA-Z0-9]+)").unwrap().captures(url).map(|c| c[1].to_string())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported Dailymotion link: expected …/video/<id>")?;
    let d = http.get_json(&format!("https://www.dailymotion.com/player/metadata/video/{id}"), &[])?;
    if let Some(msg) = d.pointer("/error/message").and_then(Value::as_str) {
        return Err(format!("Dailymotion says: {msg}"));
    }
    let master = d.pointer("/qualities/auto/0/url").and_then(Value::as_str).ok_or("This Dailymotion video has no playable stream")?;
    let subtitles = d.pointer("/subtitles/data")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(lang, t)| {
            Some(Subtitle {
                lang: lang.clone(),
                name: t["label"].as_str().unwrap_or("").to_string(),
                url: t.pointer("/urls/0").and_then(Value::as_str)?.to_string(),
                ext: "vtt".into(),
                auto: false,
            })
        })
        .collect();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: d["title"].as_str().unwrap_or(&id).to_string(),
        uploader: d.pointer("/owner/screenname").and_then(Value::as_str).map(str::to_string),
        duration: d["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: d.pointer("/posters/720").and_then(Value::as_str).map(str::to_string),
        formats: vec![crate::model::Format {
            // The CDN refuses many requests without the site as Referer.
            headers: vec![("Referer".into(), "https://www.dailymotion.com/".into())],
            ..hls_format(master)
        }],
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids() {
        assert_eq!(super::video_id("https://www.dailymotion.com/video/xc5fz7i").as_deref(), Some("xc5fz7i"));
        assert_eq!(super::video_id("https://dai.ly/x8abc").as_deref(), Some("x8abc"));
        assert_eq!(super::video_id("http://www.dailymotion.com/swf/video/x3n92nf").as_deref(), Some("x3n92nf"));
        assert_eq!(super::video_id("http://www.dailymotion.com/swf/x3n92nf").as_deref(), Some("x3n92nf"));
    }
}
