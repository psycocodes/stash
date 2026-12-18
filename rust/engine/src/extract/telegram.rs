//! Telegram public-channel posts with a video (`t.me/<channel>/<id>`): the `?embed=1&single` frame
//! carries the post's video as a direct MP4 on Telegram's CDN. Private channels, `t.me/s/` previews,
//! text-only posts and photos fail with an error. Only the first video of a post is listed.
//!
//! Independent implementation; yt-dlp's `telegram.py` (Unlicense) was read for the embed query and
//! the markup classes. Verified live on 2026-12-15 with https://t.me/europa_press/613: the embed frame
//! has the video, duration 1:01, author and text; the CDN answers 206 without extra headers.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "telegram";

static VIDEO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<video[^>]+src="([^"]+)""#).unwrap());
static TEXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)tgme_widget_message_text[^>]*>(.*?)</div>").unwrap());
static AUTHOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"tgme_widget_message_owner_name[^>]*><span[^>]*>([^<]+)</span>").unwrap());
static DURATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"message_video_duration[^>]*>([\d:]+)<").unwrap());
static THUMB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"tgme_widget_message_video_thumb[^>]*background-image:url\('([^']+)'\)").unwrap());

pub fn matches(host: &str) -> bool {
    host == "t.me"
}

/// `(channel, post id)` from `t.me/<channel>/<id>`.
fn post(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        [chan, id] if !chan.is_empty() && chan.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => Some((chan.to_string(), id.to_string())),
        _ => None,
    }
}

/// `1:01` or `1:02:03` in seconds.
fn clock(s: &str) -> Option<u64> {
    s.split(':').try_fold(0, |acc, p| Some(acc * 60 + p.parse::<u64>().ok()?))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (channel, id) = post(url).ok_or("Unsupported Telegram link: expected t.me/<channel>/<post id>")?;
    let page = http.get(&format!("https://t.me/{channel}/{id}?embed=1&single"), &[])?;
    if page.status >= 400 {
        return Err(format!("Telegram answered HTTP {} for this post; it may be deleted or private", page.status));
    }
    let body = &page.body;
    let src = VIDEO.captures(body).map(|c| c[1].replace("&amp;", "&")).ok_or("This Telegram post has no video (text, photo, or unavailable post)")?;
    // The post text names the file: its first line, at most 100 characters.
    let text = TEXT
        .captures(body)
        .map(|c| ytdlp_utils::clean_html(&c[1]))
        .and_then(|t| t.lines().map(str::trim).find(|l| !l.is_empty()).map(|l| l.chars().take(100).collect::<String>()));
    let format = file_format("source", &src, "mp4");
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: text.unwrap_or_else(|| format!("Telegram {channel} {id}")),
        uploader: AUTHOR.captures(body).map(|c| c[1].trim().to_string()),
        duration: DURATION.captures(body).and_then(|c| clock(&c[1])),
        extractor: NAME.into(),
        webpage_url: format!("https://t.me/{channel}/{id}"),
        thumbnail: THUMB.captures(body).map(|c| c[1].to_string()),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{clock, post};

    #[test]
    fn links() {
        assert_eq!(post("https://t.me/europa_press/613?single"), Some(("europa_press".to_string(), "613".to_string())));
        assert_eq!(post("https://t.me/s/europa_press/613"), None);
        assert_eq!(post("https://t.me/+inviteHash"), None);
        assert_eq!(post("https://t.me/europa_press/abc"), None);
    }

    #[test]
    fn durations() {
        assert_eq!(clock("1:01"), Some(61));
        assert_eq!(clock("1:02:03"), Some(3723));
        assert_eq!(clock("x:01"), None);
    }
}
