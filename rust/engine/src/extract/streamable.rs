//! Streamable videos (`streamable.com/<id>`, `/e/<id>`, `/o/<id>`, `/s/<id>/<x>`): the public JSON
//! API at `api.streamable.com/videos/<id>` returns the processing status, title, thumbnail and
//! `files` map (`mp4`, `mp4-mobile`, …) with protocol-relative MP4 URLs, dimensions, framerate,
//! bitrate, size and duration.
//!
//! Independent implementation; yt-dlp's `streamable.py` (Unlicense) and Streamable's public video
//! API documentation were read for the status codes and JSON fields. `streamable.com` and
//! `api.streamable.com` are unreachable from India (connect timeout; a network block, not a
//! geo-lock). Verified 2026-12-16 from a Romanian VPN exit: `/dnd1` probe and download (h264
//! 1280x720 + aac, 61 s, ffmpeg decode clean), `/moo` and `/e/dnd1` probes.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use serde_json::Value;

pub const NAME: &str = "streamable";

pub fn matches(host: &str) -> bool {
    matches!(host, "streamable.com" | "www.streamable.com" | "m.streamable.com")
}

/// The video shortcode from `/<id>`, `/e/<id>`, `/o/<id>` or `/s/<id>/<x>`.
pub fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let parts: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let id = match parts.as_slice() {
        ["e" | "o", id] | ["s", id, _] => *id,
        [id] if !matches!(*id, "e" | "o" | "s") => *id,
        _ => return None,
    };
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).then(|| id.to_string())
}

fn abs_url(u: &str) -> String {
    if u.starts_with("//") {
        format!("https:{u}")
    } else {
        u.to_string()
    }
}

fn non_empty(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn parse_video(id: &str, video: &Value) -> Result<Media, String> {
    match video["status"].as_i64() {
        Some(2) => {}
        Some(0) => return Err("This Streamable video is still uploading".into()),
        Some(1) => return Err("This Streamable video is still processing".into()),
        Some(3) => {
            return Err(non_empty(&video["message"])
                .map_or_else(|| "This Streamable video is unavailable".into(), |m| format!("Streamable says: {m}")));
        }
        _ => return Err("This Streamable video is unavailable or still processing".into()),
    }

    let mut formats: Vec<Format> = Vec::new();
    let mut duration = video["duration"].as_f64();
    for (key, info) in video["files"].as_object().into_iter().flatten() {
        let Some(raw_url) = non_empty(&info["url"]) else { continue };
        let src = abs_url(&raw_url);
        let ext = ytdlp_utils::determine_ext(&src, "mp4");
        let mut f = file_format(key, &src, &ext);
        f.height = info["height"].as_u64().map(|h| h as u32);
        f.fps = info["framerate"].as_f64().filter(|&r| r > 0.0).map(|r| r.round() as u32);
        f.bitrate = info["bitrate"].as_u64();
        f.filesize = info["size"].as_u64();
        if duration.is_none() {
            duration = info["duration"].as_f64();
        }
        formats.push(f);
    }
    if formats.is_empty() {
        return Err("Streamable returned no playable video files".into());
    }

    let title = non_empty(&video["reddit_title"])
        .or_else(|| non_empty(&video["title"]))
        .unwrap_or_else(|| format!("Streamable {id}"));

    Ok(Media {
        id: id.to_string(),
        title,
        uploader: non_empty(&video["owner"]["user_name"]),
        duration: duration.filter(|&d| d > 0.0).map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: format!("https://streamable.com/{id}"),
        thumbnail: non_empty(&video["thumbnail_url"]).map(|u| abs_url(&u)),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported Streamable link: expected streamable.com/<id>")?;
    let video = http
        .get_json(&format!("https://api.streamable.com/videos/{id}"), &[("Accept", "application/json")])
        .map_err(|e| format!("This Streamable video could not be loaded: {e}"))?;
    Ok(Extracted::Media(parse_video(&id, &video)?))
}

#[cfg(test)]
mod tests {
    use super::{abs_url, matches, parse_video, video_id};
    use serde_json::json;

    #[test]
    fn hosts() {
        assert!(matches("streamable.com"));
        assert!(matches("www.streamable.com"));
        assert!(matches("m.streamable.com"));
        assert!(!matches("api.streamable.com"));
    }

    #[test]
    fn links() {
        assert_eq!(video_id("https://streamable.com/moo").as_deref(), Some("moo"));
        assert_eq!(video_id("https://www.streamable.com/dnd1/").as_deref(), Some("dnd1"));
        assert_eq!(video_id("https://streamable.com/e/dnd1?autoplay=1").as_deref(), Some("dnd1"));
        assert_eq!(video_id("https://streamable.com/o/dnd1").as_deref(), Some("dnd1"));
        assert_eq!(video_id("https://streamable.com/s/okkqk/drxjds").as_deref(), Some("okkqk"));
        assert_eq!(video_id("https://streamable.com/"), None);
        assert_eq!(video_id("https://streamable.com/e/"), None);
        assert_eq!(video_id("https://streamable.com/videos/dnd1"), None);
    }

    #[test]
    fn proto_relative() {
        assert_eq!(abs_url("//cdn.streamable.com/video/mp4/moo.mp4"), "https://cdn.streamable.com/video/mp4/moo.mp4");
        assert_eq!(abs_url("https://cdn.streamable.com/video/mp4/moo.mp4"), "https://cdn.streamable.com/video/mp4/moo.mp4");
    }

    #[test]
    fn api_payload() {
        let payload = json!({
            "status": 2,
            "title": "Demo clip",
            "thumbnail_url": "//cdn.streamable.com/image/moo.jpg",
            "files": {
                "mp4": {
                    "url": "//cdn.streamable.com/video/mp4/moo.mp4?token=1",
                    "width": 1280,
                    "height": 720,
                    "framerate": 30,
                    "bitrate": 4607887,
                    "size": 14230108,
                    "duration": 24.002
                },
                "mp4-mobile": {
                    "url": "//cdn.streamable.com/video/mp4-mobile/moo.mp4?token=1",
                    "width": 640,
                    "height": 360,
                    "framerate": 29.97,
                    "bitrate": 800000,
                    "size": 3500000,
                    "duration": 24.002
                }
            }
        });
        let m = parse_video("moo", &payload).expect("valid payload");
        assert_eq!(m.title, "Demo clip");
        assert_eq!(m.duration, Some(24));
        assert_eq!(m.thumbnail.as_deref(), Some("https://cdn.streamable.com/image/moo.jpg"));
        assert_eq!(m.formats.len(), 2);
        let hd = m.formats.iter().find(|f| f.id == "mp4").unwrap();
        assert_eq!(hd.url, "https://cdn.streamable.com/video/mp4/moo.mp4?token=1");
        assert_eq!(hd.height, Some(720));
        assert_eq!(hd.fps, Some(30));
        assert_eq!(hd.bitrate, Some(4607887));
        assert_eq!(hd.filesize, Some(14230108));
    }

    #[test]
    fn unavailable_status() {
        let processing = json!({"status": 1, "files": {}});
        assert!(parse_video("moo", &processing).is_err());
    }
}
