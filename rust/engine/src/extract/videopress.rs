//! WordPress VideoPress videos by guid, through the public WordPress.com REST API
//! (`public-api.wordpress.com/rest/v1.1/videos/<id>`, no sign-in). Accepts
//! `videopress.com/embed/<id>`, `videopress.com/v/<id>` and `video.wordpress.com/embed/<id>`.
//! Formats: the transcoded MP4 tiers (`std`, `dvd`, `hd`) and the `original` upload when public.
//! Videos rated above general audiences, which the API only answers with a birth date, are not
//! supported (no age is declared on the viewer's behalf).
//!
//! Independent implementation; yt-dlp's `videopress.py` (Unlicense) was read for the endpoint,
//! the field list and the file layout. Verified live on 2026-12-16 (see `SITES`).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "videopress";

static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:embed|v)/([0-9A-Za-z]{8})/?$").unwrap());
static IFRAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<iframe[^>]+src=["'](?:https?:)?//(?:videopress\.com|video(?:\.word)?press\.com)/embed/([0-9A-Za-z]{8})\b"#).unwrap()
});

pub fn matches(host: &str) -> bool {
    matches!(host, "videopress.com" | "www.videopress.com" | "video.wordpress.com" | "videowordpress.com")
}

/// Canonical `videopress.com/embed/<id>` URLs for the VideoPress iframes on a page.
pub fn find_embeds(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for c in IFRAME.captures_iter(html) {
        let url = format!("https://videopress.com/embed/{}", &c[1]);
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    matches(u.host_str()?).then(|| PATH.captures(u.path()).map(|c| c[1].to_string())).flatten()
}

/// The MP4 files of an API answer; `file_url_base` is a directory URL the file names are joined onto.
fn tier_formats(video: &serde_json::Value) -> Vec<Format> {
    let base = video["file_url_base"]["https"].as_str().or(video["file_url_base"]["http"].as_str()).unwrap_or("");
    let (w, h) = (video["width"].as_u64().filter(|w| *w > 0), video["height"].as_u64());
    let source_height = h.map(|h| h as u32);
    let mut out = Vec::new();
    // The tiers are scaled to fixed widths (400, 640, 1280: 224p, 360p, 720p on the 16:9 demo, read with ffprobe on 2026-12-16).
    for (tier, tier_width) in [("std", 400u64), ("dvd", 640), ("hd", 1280)] {
        let Some(path) = video["files"][tier]["mp4"].as_str() else { continue };
        let mut f = file_format(&format!("{tier}-mp4"), &format!("{base}{path}"), "mp4");
        f.height = match (w, h) {
            (Some(w), Some(h)) if tier_width < w => Some((tier_width * h / w) as u32 & !1),
            _ => source_height,
        };
        out.push(f);
    }
    if let Some(original) = video["original"].as_str().filter(|u| u.starts_with("https://")) {
        let mut f = file_format("original", original, "mp4");
        f.height = source_height;
        out.push(f);
    }
    out
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or_else(|| format!("Unsupported VideoPress link: {url}. Use videopress.com/embed/<id> or videopress.com/v/<id>"))?;
    let api = format!(
        "https://public-api.wordpress.com/rest/v1.1/videos/{id}?fields=description,duration,file_url_base,files,height,original,poster,rating,title,upload_date,width"
    );
    let video = http.get_json(&api, &[]).map_err(|e| format!("VideoPress has no public video {id} ({e})"))?;
    let formats = tier_formats(&video);
    if formats.is_empty() {
        return Err(format!("VideoPress gave no playable file for {id}"));
    }
    let title = video["title"].as_str().map(str::trim).filter(|t| !t.is_empty()).unwrap_or(id.as_str()).to_string();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title,
        uploader: None,
        duration: video["duration"].as_f64().map(|ms| (ms / 1000.0) as u64),
        extractor: NAME.into(),
        webpage_url: format!("https://videopress.com/embed/{id}"),
        thumbnail: video["poster"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{find_embeds, tier_formats, video_id};

    #[test]
    fn ids() {
        assert_eq!(video_id("https://videopress.com/embed/kUJmAcSf").as_deref(), Some("kUJmAcSf"));
        assert_eq!(video_id("https://video.wordpress.com/embed/kUJmAcSf?hd=1").as_deref(), Some("kUJmAcSf"));
        assert_eq!(video_id("https://videopress.com/v/kUJmAcSf").as_deref(), Some("kUJmAcSf"));
        assert_eq!(video_id("https://videopress.com/features"), None);
        assert_eq!(video_id("https://example.com/embed/kUJmAcSf"), None);
    }

    #[test]
    fn embeds() {
        let html = r#"<iframe width="560" src="https://videopress.com/embed/BZHMfMfN?hd=0&amp;autoPlay=0" allowfullscreen></iframe><iframe src='//video.wordpress.com/embed/BZHMfMfN'></iframe>"#;
        assert_eq!(find_embeds(html), vec!["https://videopress.com/embed/BZHMfMfN"]);
    }

    #[test]
    fn files() {
        let v: serde_json::Value = serde_json::from_str(
            r#"{"width":1920,"height":1080,"original":"https://videos.files.wordpress.com/kUJmAcSf/bbb.mp4",
            "files":{"std":{"mp4":"bbb_std.mp4","original_img":"x.jpg"},"hd":{"mp4":"bbb_hd.mp4"},"dvd":{"ogv":"bbb_dvd.ogv"}},
            "file_url_base":{"http":"http://videos.videopress.com/kUJmAcSf/","https":"https://videos.files.wordpress.com/kUJmAcSf/"}}"#,
        )
        .unwrap();
        let f = tier_formats(&v);
        assert_eq!(f.iter().map(|f| (f.id.as_str(), f.url.as_str(), f.height)).collect::<Vec<_>>(), vec![
            ("std-mp4", "https://videos.files.wordpress.com/kUJmAcSf/bbb_std.mp4", Some(224)),
            ("hd-mp4", "https://videos.files.wordpress.com/kUJmAcSf/bbb_hd.mp4", Some(720)),
            ("original", "https://videos.files.wordpress.com/kUJmAcSf/bbb.mp4", Some(1080)),
        ]);
    }
}
