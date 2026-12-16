//! Genius videos (`genius.com/videos/<slug>`) and articles with a video (`genius.com/a/<slug>`). The
//! page's `page_data` metadata names the Brightcove video id and its config names the Brightcove
//! account and player; the video is then fetched by the Brightcove extractor. Lyrics pages
//! (`...-lyrics`) are not supported, and neither are videos Genius embeds from other providers.
//!
//! Independent implementation; yt-dlp's `genius.py` (Unlicense) was read for where the page keeps
//! the video id and the account and player ids.

use super::brightcove;
use crate::http::Http;
use crate::model::{Extracted, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::unescape_html;

pub const NAME: &str = "genius";

/// Genius' own Brightcove account and its standard player, used when the page config is not found.
const ACCOUNT: &str = "4863540648001";
const PLAYER: &str = "S1ZcmcOC1x";

static PAGE_DATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<meta[^>]*\bitemprop="page_data"[^>]*\bcontent="([^"]*)""#).unwrap());
static PAGE_DATA_FIRST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<meta[^>]*\bcontent="([^"]*)"[^>]*\bitemprop="page_data""#).unwrap());
// The config is a JS string literal, so its quotes may arrive backslash-escaped.
static ACCOUNT_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"brightcove_account_id\\*"\s*:\s*\\*"(\d+)\\*""#).unwrap());
static PLAYER_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"brightcove_standard_web_player_id\\*"\s*:\s*\\*"([A-Za-z0-9_-]+)\\*""#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "genius.com" | "www.genius.com")
}

/// `/videos/<slug>` or `/a/<slug>`: the only page shapes that carry a video.
fn supported(url: &str) -> bool {
    let Ok(u) = url::Url::parse(url) else { return false };
    let segs: Vec<&str> = u.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect()).unwrap_or_default();
    matches!(segs.as_slice(), ["videos" | "a", _])
}

fn page_data(html: &str) -> Option<Value> {
    let raw = PAGE_DATA.captures(html).or_else(|| PAGE_DATA_FIRST.captures(html))?;
    serde_json::from_str(&unescape_html(&raw[1])).ok()
}

/// A Brightcove video id of a media record: its `provider_id`, or the `brightcove_video_id` ad key.
fn video_id(media: &Value) -> Option<String> {
    if media["provider"].as_str().is_some_and(|p| p != "brightcove") {
        return None;
    }
    let from_dfp = || {
        media["dfp_kv"].as_array()?.iter().find(|kv| kv["name"] == "brightcove_video_id")?["values"][0].as_str().map(str::to_string)
    };
    media["provider_id"].as_str().map(str::to_string).or_else(from_dfp)
}

/// The Brightcove video of the page: the page's own video, else the first video of an article.
fn find_video(data: &Value) -> Option<(String, Option<String>)> {
    let article = data["article"]["media"].as_array().map(Vec::as_slice).unwrap_or_default();
    std::iter::once(&data["video"]).chain(article.iter()).find_map(|m| Some((video_id(m)?, m["title"].as_str().map(str::to_string))))
}

/// The Brightcove player link for a video, with the account and player the page's config names.
fn player_url(html: &str, video: &str) -> String {
    let account = ACCOUNT_ID.captures(html).map_or(ACCOUNT, |c| c.get(1).map_or(ACCOUNT, |m| m.as_str()));
    let player = PLAYER_ID.captures(html).map_or(PLAYER, |c| c.get(1).map_or(PLAYER, |m| m.as_str()));
    format!("https://players.brightcove.net/{account}/{player}_default/index.html?videoId={video}")
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    if !supported(url) {
        return Err("Unsupported Genius link: expected a video (genius.com/videos/<slug>) or an article with a video (genius.com/a/<slug>)".into());
    }
    let page = http.get(url, &[])?;
    if page.status == 404 {
        return Err("Genius says this page does not exist".into());
    }
    if page.status >= 400 {
        return Err(format!("Genius answered HTTP {}", page.status));
    }
    let data = page_data(&page.body).ok_or("Genius page has no readable page data")?;
    let (video, title) = find_video(&data).ok_or("This Genius page has no Brightcove video")?;
    let mut out = brightcove::extract(http, &player_url(&page.body, &video), opts)?;
    if let Extracted::Media(m) = &mut out {
        m.extractor = NAME.into();
        m.webpage_url = url.to_string();
        if let Some(t) = title {
            m.title = t;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<head><meta itemprop="page_data" content="{&quot;video&quot;:{&quot;provider&quot;:&quot;brightcove&quot;,&quot;provider_id&quot;:&quot;6313303597112&quot;,&quot;title&quot;:&quot;Vince Staples &amp; co&quot;}}">
<script>window.__APP_CONFIG__ = JSON.parse('{\"brightcove_account_id\":\"4863540648001\",\"brightcove_standard_web_player_id\":\"S1ZcmcOC1x\"}');</script>"#;

    #[test]
    fn links() {
        assert!(supported("https://genius.com/videos/Vince-staples-breaks-down-the-meaning-of-when-sparks-fly"));
        assert!(supported("https://genius.com/a/some-article"));
        assert!(!supported("https://genius.com/Lil-baby-heyy-lyrics"));
        assert!(!supported("https://genius.com/"));
    }

    #[test]
    fn video_from_page() {
        let d = page_data(PAGE).unwrap();
        assert_eq!(find_video(&d), Some(("6313303597112".into(), Some("Vince Staples & co".into()))));
        assert_eq!(
            player_url(PAGE, "6313303597112"),
            "https://players.brightcove.net/4863540648001/S1ZcmcOC1x_default/index.html?videoId=6313303597112"
        );
        assert!(player_url("<html>", "1").contains("/4863540648001/S1ZcmcOC1x_default/"));
    }

    #[test]
    fn article_media_and_foreign_provider() {
        let d: Value = serde_json::json!({"video": null, "article": {"media": [
            {"provider": "youtube", "provider_id": "abc"},
            {"dfp_kv": [{"name": "topic", "values": []}, {"name": "brightcove_video_id", "values": ["99"]}]}]}});
        assert_eq!(find_video(&d).map(|v| v.0), Some("99".into()));
        assert_eq!(find_video(&serde_json::json!({"video": {"provider": "youtube", "provider_id": "x"}})), None);
    }
}
