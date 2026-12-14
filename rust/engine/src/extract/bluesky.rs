//! Bluesky posts with video, through the public AppView API (no login).
//!
//! Independent implementation; yt-dlp's `bluesky.py` (Unlicense) was read for the API shape.
//! Verified live on 2026-12-15. Posts restricted to signed-in users are not supported.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "bluesky";

pub fn matches(host: &str) -> bool {
    matches!(host.trim_start_matches("www."), "bsky.app")
}

/// `(handle or DID, post id)` from bsky.app/profile/<who>/post/<id>.
pub fn post_ref(url: &str) -> Option<(String, String)> {
    let c = Regex::new(r"bsky\.app/profile/([^/?#]+)/post/([a-z0-9]+)").unwrap().captures(url)?;
    Some((c[1].to_string(), c[2].to_string()))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (who, rkey) = post_ref(url).ok_or("Unsupported Bluesky link: expected bsky.app/profile/<user>/post/<id>")?;
    let uri = format!("at://{who}/app.bsky.feed.post/{rkey}");
    let api = format!(
        "https://public.api.bsky.app/xrpc/app.bsky.feed.getPostThread?depth=0&uri={}",
        url::form_urlencoded::byte_serialize(uri.as_bytes()).collect::<String>()
    );
    let d = http.get_json(&api, &[])?;
    if let Some(msg) = d["message"].as_str() {
        return Err(format!("Bluesky says: {msg}"));
    }
    let post = &d["thread"]["post"];
    let embed = &post["embed"];
    let playlist = embed["playlist"]
        .as_str()
        .or_else(|| embed.pointer("/media/playlist").and_then(Value::as_str))
        .ok_or("This Bluesky post has no video")?;
    let handle = post.pointer("/author/handle").and_then(Value::as_str).unwrap_or(&who).to_string();
    let text = post.pointer("/record/text").and_then(Value::as_str).unwrap_or("").trim();
    let title = if text.is_empty() { format!("{handle} {rkey}") } else { format!("{handle} - {}", text.chars().take(80).collect::<String>()) };
    Ok(Extracted::Media(Media {
        id: rkey,
        title,
        uploader: Some(handle),
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: embed["thumbnail"].as_str().map(str::to_string),
        formats: vec![hls_format(playlist)],
        subtitles: vec![],
        filename: None,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn refs() {
        assert_eq!(
            super::post_ref("https://bsky.app/profile/bsky.app/post/3l6oveex3ii2l"),
            Some(("bsky.app".into(), "3l6oveex3ii2l".into()))
        );
    }
}
