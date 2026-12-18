//! LinkedIn public posts with video (`linkedin.com/posts/<slug>-<id>-<code>` and
//! `linkedin.com/feed/update/urn:li:activity:<id>`): the progressive MP4 renditions and the
//! WebVTT captions that the post page lists on its `<video>` element. Posts without a video, and
//! posts that need a login, fail with a plain error.
//!
//! Independent implementation; yt-dlp's `linkedin.py` (Unlicense) was read for the two link shapes
//! and the `data-sources` attribute. Verified live on 2026-12-15 with
//! `the-mathworks_2_what-is-mathworks-cloud-center-activity-7151241570371948544-4Gu7` in both URL
//! forms: 200, three MP4 renditions (360p, 640p, 720p) and an English VTT; the 720p file answered
//! 206 video/mp4 for a 1-byte range.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "linkedin";

static VIDEO_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<video[^>]*>").unwrap());
static HEIGHT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"mp4-(\d+)p").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "linkedin.com" | "www.linkedin.com")
}

/// Activity id (all digits) from a `/posts/<slug>-<id>-<4 chars>` or `/feed/update/urn:li:activity:<id>` link.
pub fn post_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let p = u.path();
    let id = if let Some(seg) = p.strip_prefix("/posts/") {
        let mut parts = seg.trim_end_matches('/').rsplit('-');
        let code = parts.next()?;
        let id = parts.next()?;
        (code.len() == 4 && code.chars().all(|c| c.is_ascii_alphanumeric())).then_some(id)?
    } else {
        p.strip_prefix("/feed/update/urn:li:activity:")?.trim_end_matches('/')
    };
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

/// One attribute's value from a tag, HTML-unescaped (the sources list is stored with `&quot;`).
fn attr(tag: &str, name: &str) -> Option<String> {
    let re = Regex::new(&format!(r#"\s{name}="([^"]*)""#)).ok()?;
    Some(ytdlp_utils::unescape_html(&re.captures(tag)?[1]))
}

/// The content of an Open Graph `<meta>` tag, whichever order its attributes come in.
fn meta(html: &str, prop: &str) -> Option<String> {
    let re = Regex::new(&format!(r#"<meta\s[^>]*property="{prop}"[^>]*>"#)).ok()?;
    attr(re.find(html)?.as_str(), "content")
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = post_id(url).ok_or("Unsupported LinkedIn link: expected a public post (linkedin.com/posts/… or /feed/update/urn:li:activity:…)")?;
    let page = http.get(url, &[("Accept-Language", "en-US,en;q=0.9")])?;
    if page.status >= 400 {
        return Err(format!("LinkedIn says: HTTP {} for this post", page.status));
    }
    let tag = VIDEO_TAG.find(&page.body).ok_or("This LinkedIn post has no video (or it needs a login)")?.as_str();
    let sources: Vec<Value> = serde_json::from_str(&attr(tag, "data-sources").ok_or("LinkedIn gave no video sources")?)
        .map_err(|_| "LinkedIn gave unreadable video sources".to_string())?;
    let formats: Vec<_> = sources
        .iter()
        .filter_map(|s| {
            let src = s["src"].as_str()?;
            let height = HEIGHT.captures(src).and_then(|c| c[1].parse::<u32>().ok());
            let mut f = file_format(&height.map_or("mp4".into(), |h| format!("{h}p")), src, "mp4");
            f.height = height;
            f.bitrate = s["data-bitrate"].as_u64();
            Some(f)
        })
        .collect();
    if formats.is_empty() {
        return Err("LinkedIn gave no playable video for this post".into());
    }
    let subtitles = attr(tag, "data-captions-url")
        .filter(|u| u.starts_with("https://"))
        .map(|url| Subtitle { lang: attr(tag, "data-language").unwrap_or_else(|| "en".into()), name: "English".into(), url, ext: "vtt".into(), auto: false })
        .into_iter()
        .collect();
    Ok(Extracted::Media(Media {
        id,
        title: meta(&page.body, "og:title").unwrap_or_else(|| "LinkedIn post".into()),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: attr(tag, "data-poster-url").or_else(|| meta(&page.body, "og:image")),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::post_id;

    #[test]
    fn ids() {
        assert_eq!(post_id("https://www.linkedin.com/posts/the-mathworks_2_what-is-mathworks-cloud-center-activity-7151241570371948544-4Gu7").as_deref(), Some("7151241570371948544"));
        assert_eq!(post_id("https://www.linkedin.com/feed/update/urn:li:activity:7016901149999955968/?utm_source=share").as_deref(), Some("7016901149999955968"));
        assert_eq!(post_id("https://www.linkedin.com/in/someone"), None);
    }
}
