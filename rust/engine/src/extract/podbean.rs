//! Podbean episodes (`<show>.podbean.com/e/<slug>/`). The episode page carries schema.org
//! `PodcastEpisode` JSON-LD whose `associatedMedia.contentUrl` is the published audio file
//! (MP3, on Podbean's CDN, which redirects to its storage). Show and index pages are not
//! supported, and neither are private or password-protected episodes.
//!
//! Independent implementation. yt-dlp has no Podbean extractor, so this was written from the
//! page itself. Verified live on 2026-12-15: the episode page (JSON-LD with the contentUrl),
//! and the MP3 chain ends at 200 audio/mpeg. No audio body was downloaded.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::{determine_ext, unescape_html};

pub const NAME: &str = "podbean";

static JSON_LD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<script type="application/ld\+json">(.*?)</script>"#).expect("valid regex"));
static OG_IMAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"og:image" content="([^"]+)""#).expect("valid regex"));

/// A show subdomain: `<show>.podbean.com`, one label before the domain.
pub fn matches(host: &str) -> bool {
    host.strip_suffix(".podbean.com").is_some_and(|s| !s.is_empty() && !s.contains('.'))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let u = url::Url::parse(url).map_err(|e| e.to_string())?;
    let slug = u
        .path()
        .strip_prefix("/e/")
        .map(|s| s.trim_end_matches('/'))
        .filter(|s| !s.is_empty() && !s.contains('/'))
        .ok_or("Unsupported Podbean link: expected an episode page (<show>.podbean.com/e/<slug>/)")?;
    let page = http.get(url, &[("Accept", "text/html")])?;
    if page.status >= 400 {
        return Err(format!("Podbean answered HTTP {} for this episode", page.status));
    }
    let ld: Value = JSON_LD
        .captures_iter(&page.body)
        .filter_map(|c| serde_json::from_str::<Value>(&c[1]).ok())
        .find(|v| v["@type"] == "PodcastEpisode")
        .ok_or("Podbean page has no episode data (not an episode, or the page changed)")?;
    let media = ld.pointer("/associatedMedia/contentUrl").and_then(Value::as_str).filter(|m| m.starts_with("https://")).ok_or("Podbean gave no audio for this episode")?;
    let format = file_format("audio", media, &determine_ext(media, "mp3").to_ascii_lowercase());
    Ok(Extracted::Media(Media {
        id: slug.to_string(),
        title: ld["name"].as_str().unwrap_or(slug).to_string(),
        uploader: ld.pointer("/partOfSeries/name").and_then(Value::as_str).map(str::to_string),
        duration: None, // shortcut: the page's duration is not in the JSON-LD, upgrade if the downloader needs it
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: OG_IMAGE.captures(&page.body).map(|c| unescape_html(&c[1])),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn hosts() {
        assert!(matches("midnightreaders.podbean.com"));
        assert!(!matches("podbean.com"));
        assert!(!matches("a.b.podbean.com"));
        assert!(!matches("podbean.com.example.org"));
    }
}
