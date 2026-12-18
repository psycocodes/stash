//! 9GAG animated posts (`9gag.com/gag/<id>`). The post JSON from `9gag.com/v1/post?id=<id>` lists
//! each rendition under `images`: MP4 and WebM files are the formats (with VP8/VP9/H.265 copies when
//! the post has them); JPEG and PNG entries give the thumbnail. Photo posts fail with an error.
//!
//! Independent implementation; yt-dlp's `ninegag.py` (Unlicense) was read for the endpoint and the
//! rendition keys (`<key>` + `vp8Url`/`vp9Url`/`h265Url`). Verified live on 2026-12-15 with `ae5Ag7B`:
//! a plain browser-UA request answered 200 with the post (yt-dlp warns that impersonation may be
//! needed; it was not needed from this network) and the MP4 rendition answered 206.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use serde_json::Value;

pub const NAME: &str = "9gag";

pub fn matches(host: &str) -> bool {
    matches!(host, "9gag.com" | "www.9gag.com")
}

/// The post id from `9gag.com/gag/<id>`.
fn post_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        ["gag", id] if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()) => Some(id.to_string()),
        _ => None,
    }
}

/// Numbers come as JSON numbers or as strings, depending on the rendition.
fn num(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = post_id(url).ok_or("Unsupported 9GAG link: expected 9gag.com/gag/<id>")?;
    let v = http.get_json(&format!("https://9gag.com/v1/post?id={id}"), &[])?;
    let post = &v["data"]["post"];
    if post["type"].as_str() != Some("Animated") {
        return Err("This 9GAG post has no video (it is a photo or another post type)".into());
    }

    let mut formats: Vec<Format> = Vec::new();
    let mut thumbnail: Option<String> = None;
    let mut duration = None;
    // Keys are sorted (serde_json's default map), so the thumbnail choice is stable.
    for (key, img) in post["images"].as_object().into_iter().flatten() {
        let Some(src) = img["url"].as_str() else { continue };
        let ext = ytdlp_utils::determine_ext(src, "");
        match ext.as_str() {
            "jpg" | "png" => {
                thumbnail.get_or_insert_with(|| src.to_string());
            }
            "mp4" | "webm" => {
                let height = num(&img["height"]).map(|h| h as u32);
                let mut f = file_format(key, src, &ext);
                f.height = height;
                if num(&img["hasAudio"]) == Some(0) {
                    f.acodec = None;
                }
                duration = duration.or(num(&img["duration"]));
                for (field, codec) in [("vp8Url", "vp8"), ("vp9Url", "vp9"), ("h265Url", "h265")] {
                    if let Some(u) = img[field].as_str() {
                        let mut g = file_format(&format!("{key}-{codec}"), u, &ext);
                        g.vcodec = Some(codec.into());
                        g.height = height;
                        g.acodec = f.acodec.clone();
                        formats.push(g);
                    }
                }
                formats.push(f);
            }
            _ => {}
        }
    }
    if formats.is_empty() {
        return Err("This 9GAG post has no video".into());
    }

    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: ytdlp_utils::unescape_html(post["title"].as_str().unwrap_or(&id)),
        uploader: post["creator"]["fullName"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
        duration,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{num, post_id};
    use serde_json::json;

    #[test]
    fn links() {
        assert_eq!(post_id("https://9gag.com/gag/ae5Ag7B").as_deref(), Some("ae5Ag7B"));
        assert_eq!(post_id("https://www.9gag.com/gag/ajgp66G?ref=x").as_deref(), Some("ajgp66G"));
        assert_eq!(post_id("https://9gag.com/u/peterklaus12"), None);
    }

    #[test]
    fn numbers() {
        assert_eq!(num(&json!(460)), Some(460));
        assert_eq!(num(&json!("288")), Some(288));
        assert_eq!(num(&json!(null)), None);
    }
}
