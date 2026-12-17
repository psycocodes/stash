//! X / Twitter public posts through the public syndication endpoint (no login).
//!
//! Independent implementation; yt-dlp's `twitter.py` (Unlicense) was read for the endpoint and
//! token formula. Verified live on 2026-12-15 with a public video post. Protected, NSFW-gated
//! and some broadcast posts need login, which v1 does not offer.

use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol, first_thumbnail};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "x";

static DIMENSIONS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/(\d+)x(\d+)/").unwrap());

pub fn matches(host: &str) -> bool {
    let h = host.trim_start_matches("www.").trim_start_matches("mobile.").trim_start_matches("m.");
    matches!(h, "x.com" | "twitter.com" | "fxtwitter.com" | "vxtwitter.com" | "fixupx.com")
}

/// `(status id, 1-based media index)` from a post URL.
pub fn status_id(url: &str) -> Option<(String, Option<usize>)> {
    let re = Regex::new(r"/status(?:es)?/(\d+)(?:/(?:video|photo)/(\d+))?").unwrap();
    let c = re.captures(url)?;
    Some((c[1].to_string(), c.get(2).and_then(|m| m.as_str().parse().ok())))
}

/// `((id / 1e15) * PI).toString(36).replace(/(0+|\.)/g, '')`, as computed by the X web embed.
pub fn syndication_token(id: &str) -> String {
    let x = id.parse::<f64>().unwrap_or(0.0) / 1e15 * std::f64::consts::PI;
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let (mut ip, mut fp) = (x.trunc() as u64, x.fract());
    let mut int = Vec::new();
    while ip > 0 {
        int.push(D[(ip % 36) as usize]);
        ip /= 36;
    }
    int.reverse();
    let mut s = String::from_utf8(int).unwrap();
    for _ in 0..11 {
        fp *= 36.0;
        let d = fp.trunc() as usize;
        s.push(D[d.min(35)] as char);
        fp -= d as f64;
    }
    s.replace('0', "")
}

/// Post title: the user and the tweet text without t.co links, or the user and id when empty.
fn post_title(user: &str, id: &str, text: &str) -> String {
    let title: String = text.split_whitespace().filter(|w| !w.starts_with("https://t.co/")).collect::<Vec<_>>().join(" ");
    if title.is_empty() { format!("{user} {id}") } else { format!("{user} - {}", title.chars().take(80).collect::<String>()) }
}

/// One entry per carousel item: photos link to `/photo/{i}`, videos and GIFs to `/video/{i}`.
fn carousel_entries(user: &str, id: &str, details: &[&Value]) -> Vec<PlaylistEntry> {
    details
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let photo = d["type"].as_str() == Some("photo");
            PlaylistEntry {
                url: format!("https://x.com/{user}/status/{id}/{}/{}", if photo { "photo" } else { "video" }, i + 1),
                title: None,
                thumbnail: d["media_url_https"].as_str().map(str::to_string),
                duration: d.pointer("/video_info/duration_millis").and_then(Value::as_u64).map(|ms| ms / 1000),
                kind: Some(if photo { "photo" } else { "video" }.into()),
            }
        })
        .collect()
}

/// The MP4 renditions of a video or animated GIF item. An animated GIF is served as a silent MP4,
/// so it is marked for the platform finaliser to convert.
fn variant_formats(d: &Value) -> Vec<Format> {
    let gif = d["type"] == "animated_gif";
    let mut formats = Vec::new();
    for v in d.pointer("/video_info/variants").and_then(Value::as_array).into_iter().flatten() {
        let (Some(u), Some(ct)) = (v["url"].as_str(), v["content_type"].as_str()) else { continue };
        let hls = ct.contains("mpegURL") || u.contains(".m3u8");
        let height = DIMENSIONS.captures(u).and_then(|c| c[2].parse().ok());
        formats.push(Format {
            id: if hls { "hls".into() } else { format!("mp4-{}", v["bitrate"].as_u64().unwrap_or(0)) },
            url: u.to_string(),
            protocol: if hls { Protocol::Hls } else { Protocol::Https },
            ext: "mp4".into(),
            vcodec: Some("avc1".into()),
            acodec: if gif { None } else { Some("mp4a".into()) },
            height,
            fps: None,
            bitrate: v["bitrate"].as_u64(),
            filesize: None,
            language: None,
            preferred: true,
            animated_gif: gif,
            headers: vec![],
        });
    }
    formats
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, index) = status_id(url).ok_or("Unsupported X link: expected a post (…/status/<id>) URL")?;
    let token = syndication_token(&id);
    let data = http.get_json(
        &format!("https://cdn.syndication.twimg.com/tweet-result?id={id}&token={token}&lang=en"),
        &[("User-Agent", "Googlebot")],
    )?;
    if data.as_object().is_none_or(|o| o.is_empty()) {
        return Err("X returned no data: the post may be deleted, protected or age-restricted (login is v2)".into());
    }
    let user = data.pointer("/user/screen_name").and_then(Value::as_str).unwrap_or("x").to_string();
    let text = data["text"].as_str().unwrap_or("").to_string();
    let mut details: Vec<&Value> = data["mediaDetails"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    if details.is_empty() {
        if let Some(q) = data.pointer("/quoted_tweet/mediaDetails").and_then(Value::as_array) {
            details = q.iter().collect();
        }
    }
    if details.is_empty() {
        return Err("This X post has no downloadable media".into());
    }
    if index.is_none() && details.len() > 1 {
        let entries = carousel_entries(&user, &id, &details);
        let thumbnail = first_thumbnail(&entries);
        return Ok(Extracted::Playlist(Playlist { id: id.clone(), title: post_title(&user, &id, &text), extractor: NAME.into(), entries, thumbnail }));
    }
    let n = index.unwrap_or(1);
    let d = details.get(n - 1).ok_or_else(|| format!("This X post has no media item {n}"))?;
    let mut formats = Vec::new();
    match d["type"].as_str() {
        Some("video") | Some("animated_gif") => formats = variant_formats(d),
        _ => {
            let u = d["media_url_https"].as_str().ok_or("X photo has no URL")?;
            let ext = u.rsplit('.').next().unwrap_or("jpg").to_string();
            formats.push(Format {
                id: "photo".into(),
                url: format!("{u}?name=orig"),
                protocol: Protocol::Https,
                ext,
                vcodec: None,
                acodec: None,
                height: d.pointer("/original_info/height").and_then(Value::as_u64).map(|h| h as u32),
                fps: None,
                bitrate: None,
                filesize: None,
                language: None,
                preferred: true,
                animated_gif: false,
                headers: vec![],
            });
        }
    }
    Ok(Extracted::Media(Media {
        id: if n > 1 { format!("{id}_{n}") } else { id.clone() },
        title: post_title(&user, &id, &text),
        uploader: Some(user),
        duration: d.pointer("/video_info/duration_millis").and_then(Value::as_u64).map(|ms| ms / 1000),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: d["media_url_https"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_token() {
        assert_eq!(status_id("https://x.com/a/status/1790637656616943991?s=20"), Some(("1790637656616943991".into(), None)));
        assert_eq!(status_id("https://twitter.com/a/status/12/video/2"), Some(("12".into(), Some(2))));
        // Prefix matches the browser's Number.toString(36); the server accepted this token live.
        assert!(syndication_token("1790637656616943991").starts_with("4c9gcitu1v"));
    }

    #[test]
    fn mixed_carousel_labels_photos_and_videos() {
        let photo = serde_json::json!({"type": "photo", "media_url_https": "https://pbs.example/p.jpg"});
        let video = serde_json::json!({"type": "video", "media_url_https": "https://pbs.example/v.jpg",
            "video_info": {"duration_millis": 12345}});
        let details = [&photo, &video];
        let entries = carousel_entries("ADNanime", "99", &details);
        assert_eq!(entries[0].url, "https://x.com/ADNanime/status/99/photo/1");
        assert_eq!(entries[0].kind.as_deref(), Some("photo"));
        assert_eq!(entries[0].thumbnail.as_deref(), Some("https://pbs.example/p.jpg"));
        assert_eq!(entries[0].duration, None);
        assert_eq!(entries[1].url, "https://x.com/ADNanime/status/99/video/2");
        assert_eq!(entries[1].kind.as_deref(), Some("video"));
        assert_eq!(entries[1].duration, Some(12));
        assert_eq!(first_thumbnail(&entries).as_deref(), Some("https://pbs.example/p.jpg"));
    }

    #[test]
    fn animated_gif_is_marked_and_keeps_the_mp4_download() {
        let gif = serde_json::json!({"type": "animated_gif", "video_info": {"variants": [
            {"url": "https://video.twimg.com/tweet_video/x.mp4", "content_type": "video/mp4", "bitrate": 0}]}});
        let f = variant_formats(&gif);
        assert_eq!((f.len(), f[0].ext.as_str(), f[0].acodec.is_none(), f[0].animated_gif), (1, "mp4", true, true));
        let video = serde_json::json!({"type": "video", "video_info": {"variants": [
            {"url": "https://video.twimg.com/ext_tw_video/1/pu/vid/320x320/a.mp4", "content_type": "video/mp4", "bitrate": 832000}]}});
        let f = variant_formats(&video);
        assert_eq!((f[0].id.as_str(), f[0].acodec.as_deref(), f[0].animated_gif), ("mp4-832000", Some("mp4a"), false));
    }

    #[test]
    fn title_uses_user_and_text_without_tco_links() {
        assert_eq!(post_title("u", "1", "hi https://t.co/x there"), "u - hi there");
        assert_eq!(post_title("u", "1", "https://t.co/x"), "u 1");
    }
}
