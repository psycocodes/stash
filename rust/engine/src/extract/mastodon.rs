//! Mastodon (and Mastodon-API) public posts with one video, on any host: `https://<host>/@user/<id>`,
//! `https://<host>/@user/<id>/embed` and `https://<host>/@user@other.host/<id>`. Unlike the host-table
//! extractors, the host is unknown in advance, so this is not in the host table: `status_ref` is the
//! path-shape check (like PeerTube's `video_id`) and `extract` asks that same host's API for the post.
//!
//! Independent implementation. yt-dlp has no Mastodon extractor (its generic extractor reads these
//! pages), so the endpoint was checked against the Mastodon API itself. Verified live on 2026-12-15 on
//! mastodon.social and infosec.exchange. Not handled: posts without a video, polls, accounts, hashtags.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "mastodon";

static POST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/@[\w.-]+(?:@[\w.-]+)?/(\d+)(?:/embed)?/?$").unwrap());
/// Mastodon's embed snippets: an iframe `src` or a blockquote `data-embed-url`, both ending in `/embed`.
static EMBED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:<iframe[^>]*\ssrc|data-embed-url)=["'](https?://[\w.-]+/@[\w.-]+(?:@[\w.-]+)?/\d+)/embed["']"#).unwrap()
});

/// `(host, id)` for a post URL on any host. The id is the one that host's API knows.
pub fn status_ref(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    let id = POST.captures(u.path())?[1].to_string();
    Some((u.host_str()?.to_string(), id))
}

/// Canonical post URLs (`https://<host>/@user/<id>`) for Mastodon embeds on a page.
pub fn find_embeds(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for c in EMBED.captures_iter(html) {
        let url = c[1].to_string();
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (host, id) = status_ref(url).ok_or_else(|| format!("Unsupported Mastodon link: {url}. Use https://<instance>/@user/<id>"))?;
    let s = http
        .get_json(&format!("https://{host}/api/v1/statuses/{id}"), &[("Accept", "application/json")])
        .map_err(|_| format!("{host} has no public post {id}"))?;
    let m = s["media_attachments"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|m| matches!(m["type"].as_str(), Some("video" | "gifv")))
        .ok_or("This Mastodon post has no video")?;
    let file = m["url"].as_str().ok_or("Mastodon gave no file for this video")?;
    let o = &m["meta"]["original"];
    let mut f = file_format("original", file, &ytdlp_utils::determine_ext(file, "mp4"));
    f.height = o["height"].as_u64().map(|h| h as u32);
    f.bitrate = o["bitrate"].as_u64();
    // Mastodon has no titles: the first line of the post text stands in.
    let text = ytdlp_utils::clean_html(s["content"].as_str().unwrap_or(""));
    let title = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|l| l.chars().take(100).collect::<String>())
        .unwrap_or_else(|| format!("Mastodon post {id}"));
    Ok(Extracted::Media(Media {
        id,
        title,
        uploader: s.pointer("/account/acct").and_then(Value::as_str).map(str::to_string),
        duration: o["duration"].as_f64().map(|d| d as u64),
        extractor: NAME.into(),
        webpage_url: s["url"].as_str().unwrap_or(url).to_string(),
        thumbnail: m["preview_url"].as_str().map(str::to_string),
        formats: vec![f],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{find_embeds, status_ref};

    #[test]
    fn post_refs() {
        assert_eq!(
            status_ref("https://mastodon.social/@cupure/117788210488993177"),
            Some(("mastodon.social".into(), "117788210488993177".into()))
        );
        assert_eq!(status_ref("https://infosec.exchange/@catsalad/117789043595836070/embed").map(|r| r.1).as_deref(), Some("117789043595836070"));
        assert_eq!(status_ref("https://mastodon.social/@cupure"), None);
        assert_eq!(status_ref("https://example.com/@x/abc"), None);
    }

    #[test]
    fn embeds() {
        let html = r#"<iframe src="https://mastodon.social/@cupure/117788210488993177/embed" class="mastodon-embed"></iframe>"#;
        assert_eq!(find_embeds(html), vec!["https://mastodon.social/@cupure/117788210488993177"]);
    }
}
