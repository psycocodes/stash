//! Likee videos (`likee.video/@<user>/video/<id>`, `likee.video/v/<code>`): the MP4 named in the
//! page's `window.data = {…};` object, with and without the watermark. User pages are not supported.
//!
//! Independent implementation; yt-dlp's `likee.py` (Unlicense) was read for the page object and
//! the watermark-free URL (`_4` removed from the file name). UNVERIFIED against the live site:
//! every Likee page answered by redirecting to `/notfound` from the test network on 2026-12-16
//! (the region, or the site, refuses it), so this is built and tested only on a synthetic page
//! shaped like yt-dlp's description. Needs a check from another network.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::{js_to_json, unescape_html};

pub const NAME: &str = "likee";

static WINDOW_DATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"window\.data\s*=\s*(\{.+?\});").expect("valid regex"));
static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:[^/]+/video/|v/)(\w+)/?$").expect("valid regex"));

pub fn matches(host: &str) -> bool {
    matches!(host, "likee.video" | "www.likee.video")
}

fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    PATH.captures(u.path()).map(|c| c[1].to_string())
}

fn from_page(html: &str, id: &str, url: &str) -> Result<Extracted, String> {
    let raw = WINDOW_DATA.captures(html).ok_or("Likee page has no video data (deleted, private, or not available in this region)")?;
    let info: Value = serde_json::from_str(&js_to_json(&raw[1], &[], false)?).map_err(|e| format!("Likee video data is unreadable: {e}"))?;
    let video = info["video_url"]
        .as_str()
        .or_else(|| info["originVideoInfo"]["video_url"].as_str())
        .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
        .ok_or("This Likee video was deleted")?;
    let height = info["video_height"].as_u64().map(|h| h as u32);
    let mut formats = Vec::new();
    // The watermark-free copy is the same name without `_4`; the watermarked URL stays as the fallback.
    for (fid, u, preferred) in [("mp4-without-watermark", video.replace("_4", ""), true), ("mp4-with-watermark", video.to_string(), false)] {
        if formats.iter().all(|f: &crate::model::Format| f.url != u) {
            let mut f = file_format(fid, &u, "mp4");
            (f.height, f.preferred) = (height, preferred);
            formats.push(f);
        }
    }
    let text = |k: &str| info[k].as_str().map(|s| unescape_html(s.trim())).filter(|s| !s.is_empty());
    Ok(Extracted::Media(Media {
        id: id.into(),
        title: text("msgText").unwrap_or_else(|| format!("likee video #{id}")),
        uploader: text("nick_name"),
        duration: None, // yt-dlp's `option_data.dur` is in odd units; not trusted without a live page
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: text("coverUrl").filter(|u| u.starts_with("https://")),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported Likee link: expected likee.video/@<user>/video/<id> or likee.video/v/<code>")?;
    let page = http.get(url, &[])?;
    if page.status >= 400 || page.final_url.contains("/notfound") {
        return Err("This Likee video was not found (deleted, private, or not available in this region)".into());
    }
    from_page(&page.body, &id, url)
}

#[cfg(test)]
mod tests {
    use super::{from_page, matches, video_id};
    use crate::model::Extracted;

    // Synthetic page shaped like yt-dlp's description of Likee's `window.data`.
    const PAGE: &str = r#"<html><script>window.data = {msgText: 'Dance &amp; fun', nick_name: 'Some One', video_url: 'https://video.example.net/a/b_4.mp4', video_height: 1280, coverUrl: 'https://img.example.net/c.jpg', originVideoInfo: {}};</script></html>"#;

    #[test]
    fn links() {
        assert!(matches("likee.video") && matches("www.likee.video") && !matches("likee.video.example"));
        assert_eq!(video_id("https://likee.video/@u/video/7093444807096327263").as_deref(), Some("7093444807096327263"));
        assert_eq!(video_id("https://www.likee.video/v/k6QcOp").as_deref(), Some("k6QcOp"));
        assert_eq!(video_id("https://likee.video/@u"), None);
    }

    #[test]
    fn parses_window_data() {
        let Extracted::Media(m) = from_page(PAGE, "k6QcOp", "https://likee.video/v/k6QcOp").unwrap() else { panic!() };
        assert_eq!((m.title.as_str(), m.uploader.as_deref()), ("Dance & fun", Some("Some One")));
        let urls: Vec<_> = m.formats.iter().map(|f| (f.id.as_str(), f.url.as_str(), f.preferred, f.height)).collect();
        assert_eq!(
            urls,
            vec![
                ("mp4-without-watermark", "https://video.example.net/a/b.mp4", true, Some(1280)),
                ("mp4-with-watermark", "https://video.example.net/a/b_4.mp4", false, Some(1280)),
            ]
        );
    }

    #[test]
    fn deleted_or_missing() {
        let e = from_page("<html>window.data = {video_url: ''};</html>", "x", "u").unwrap_err();
        assert!(e.contains("deleted"), "{e}");
        assert!(from_page("<html></html>", "x", "u").unwrap_err().contains("no video data"));
    }
}
