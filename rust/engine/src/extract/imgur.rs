//! Imgur posts, albums and galleries through the public API with the web client's id (the same
//! public id the imgur.com site and yt-dlp use; not a user credential).
//!
//! Independent implementation; yt-dlp's `imgur.py` (Unlicense) was read for the API shape and the
//! `.mp4` rendition of animated images. Verified live on 2026-12-15.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry, first_thumbnail};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "imgur";

const CLIENT_ID: &str = "546c25a59c58ad7";

pub fn matches(host: &str) -> bool {
    matches!(host.trim_start_matches("www.").trim_start_matches("m."), "imgur.com" | "i.imgur.com")
}

/// `(kind, id)`: kind is "media", "albums" or "posts" (galleries), as the API names them.
pub fn post_ref(url: &str) -> Option<(&'static str, String)> {
    let u = url::Url::parse(url).ok()?;
    let path = u.path();
    let id = |s: &str| s.rsplit('-').next().unwrap_or(s).split('.').next().unwrap_or(s).to_string();
    let c = Regex::new(r"^/(?:(a|gallery|(?:t|topic|r)/[^/]+)/)?([^/]+)/?$").unwrap().captures(path)?;
    let kind = match c.get(1).map(|m| m.as_str()) {
        Some("a") => "albums",
        Some(_) => "posts",
        None => "media",
    };
    let id = id(&c[2]);
    (id.len() >= 5 && id.chars().all(|c| c.is_ascii_alphanumeric())).then_some((kind, id))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (kind, id) = post_ref(url).ok_or("Unsupported Imgur link: expected imgur.com/<id>, /a/<id> or /gallery/<id>")?;
    let api = format!("https://api.imgur.com/post/v1/{kind}/{id}?client_id={CLIENT_ID}&include=media%2Caccount");
    let d = http.get_json(&api, &[]).map_err(|e| format!("Imgur post not found or private ({e})"))?;
    let media = d["media"].as_array().cloned().unwrap_or_default();
    let title = d["title"].as_str().filter(|t| !t.is_empty()).unwrap_or(&id).to_string();
    if d["is_album"].as_bool() == Some(true) && media.len() > 1 {
        let entries: Vec<PlaylistEntry> = media
            .iter()
            .filter_map(|m| {
                let mid = m["id"].as_str()?;
                Some(PlaylistEntry {
                    url: format!("https://imgur.com/{mid}"),
                    title: m.pointer("/metadata/title").and_then(Value::as_str).filter(|t| !t.is_empty()).map(str::to_string),
                    // Same thumbnail URL the single-item branch below uses.
                    thumbnail: Some(format!("https://i.imgur.com/{mid}h.jpg")),
                    duration: None,
                    kind: Some(if m["type"].as_str() == Some("video") { "video" } else { "photo" }.into()),
                })
            })
            .collect();
        let thumbnail = first_thumbnail(&entries);
        return Ok(Extracted::Playlist(Playlist { id: id.clone(), title, extractor: NAME.into(), entries, thumbnail }));
    }
    let m = media.first().ok_or("This Imgur post has no media")?;
    let mid = m["id"].as_str().unwrap_or(&id);
    let animated = m["type"].as_str() == Some("video") || m.pointer("/metadata/is_animated").and_then(Value::as_bool) == Some(true);
    let mut formats = Vec::new();
    if animated {
        let mut f = file_format("mp4", &format!("https://i.imgur.com/{mid}.mp4"), "mp4");
        f.height = m["height"].as_u64().map(|h| h as u32);
        if m.pointer("/metadata/has_sound").and_then(Value::as_bool) == Some(false) {
            f.acodec = None;
        }
        formats.push(f);
    }
    if let Some(src) = m["url"].as_str().filter(|s| !(animated && s.ends_with(".mp4"))) {
        let ext = m["ext"].as_str().unwrap_or("jpg");
        let mut f = file_format(ext, src, ext);
        f.filesize = m["size"].as_u64();
        f.preferred = !animated;
        formats.push(f);
    }
    let media_title = m.pointer("/metadata/title").and_then(Value::as_str).filter(|t| !t.is_empty()).map_or(title, str::to_string);
    Ok(Extracted::Media(Media {
        id: mid.to_string(),
        title: media_title,
        uploader: d.pointer("/account/username").and_then(Value::as_str).map(str::to_string),
        duration: m.pointer("/metadata/duration").and_then(Value::as_f64).filter(|&s| s > 0.0).map(|s| s.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: Some(format!("https://i.imgur.com/{mid}h.jpg")),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::post_ref;

    #[test]
    fn refs() {
        assert_eq!(post_ref("https://imgur.com/A61SaA1"), Some(("media", "A61SaA1".into())));
        assert_eq!(post_ref("https://imgur.com/mrw-gifv-is-up-running-without-any-bugs-A61SaA1"), Some(("media", "A61SaA1".into())));
        assert_eq!(post_ref("https://i.imgur.com/A61SaA1.gifv"), Some(("media", "A61SaA1".into())));
        assert_eq!(post_ref("https://imgur.com/a/j6Orj"), Some(("albums", "j6Orj".into())));
        assert_eq!(post_ref("https://imgur.com/gallery/some-title-Q95ko"), Some(("posts", "Q95ko".into())));
        assert_eq!(post_ref("https://imgur.com/r/aww/VQcQPhM"), Some(("posts", "VQcQPhM".into())));
        assert_eq!(post_ref("https://imgur.com/topic/Funny/N8rOudd"), Some(("posts", "N8rOudd".into())));
    }
}
