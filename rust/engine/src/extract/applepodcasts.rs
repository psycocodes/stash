//! Apple Podcasts episodes (`podcasts.apple.com/<country>/podcast/<slug>/id<show>?i=<episode>`).
//! The episode page embeds its own data as JSON (`serialized-server-data`), including the
//! enclosure URL of the plain MP3/M4A file, so no API token is needed. Episodes whose page does
//! not carry that data are refused; Apple's catalogue API needs a web-player bearer token that
//! this engine does not fetch.
//!
//! Independent implementation; yt-dlp's `applepodcasts.py` (Unlicense) was read for the page
//! structure and field mapping. Verified live on 2026-12-15 with the test episode (page JSON,
//! enclosure 200 audio/mpeg, yt-dlp metadata agrees on title and duration).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "applepodcasts";

static SERVER_DATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<script[^>]*id=["']serialized-server-data["'][^>]*>(.*?)</script>"#).expect("valid regex"));
static OG_IMAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<meta property="og:image" content="([^"]+)""#).expect("valid regex"));

pub fn matches(host: &str) -> bool {
    host == "podcasts.apple.com"
}

/// The episode id from `?i=<digits>`; show-only links have none.
fn episode_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    u.query_pairs().find(|(k, _)| k == "i").map(|(_, v)| v.into_owned()).filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = episode_id(url).ok_or("Unsupported Apple Podcasts link: expected an episode link with ?i=<id>")?;
    let page = http.get(url, &[("Accept", "text/html")])?;
    if page.status >= 400 {
        return Err(format!("Apple Podcasts answered HTTP {} for this episode", page.status));
    }
    let data: serde_json::Value = SERVER_DATA
        .captures(&page.body)
        .and_then(|c| serde_json::from_str(&c[1]).ok())
        .ok_or("Apple Podcasts episode page has no episode data")?;
    // The episode card is the share button's model in the page's first section.
    let model = data["data"][0]["data"]["headerButtonItems"]
        .as_array()
        .and_then(|items| items.iter().find(|i| i["$kind"] == "share" && i["modelType"] == "EpisodeLockup"))
        .map(|i| &i["model"])
        .ok_or("Apple Podcasts episode page has no episode data")?;
    let stream = model.pointer("/playAction/episodeOffer/streamUrl").and_then(|s| s.as_str()).ok_or("This Apple Podcasts episode has no downloadable audio")?;
    let ext = ytdlp_utils::determine_ext(stream, "mp3");
    let format = file_format("audio", stream, &ext.to_ascii_lowercase());
    Ok(Extracted::Media(Media {
        id,
        title: model["title"].as_str().unwrap_or("Apple Podcasts episode").to_string(),
        uploader: None,
        duration: model["duration"].as_str().and_then(|d| d.parse().ok()).or(model["duration"].as_u64()),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: OG_IMAGE.captures(&page.body).map(|c| c[1].to_string()),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::episode_id;

    #[test]
    fn episode_ids() {
        assert_eq!(episode_id("https://podcasts.apple.com/us/podcast/207-whitney-webb-returns/id1135137367?i=1000482637777").as_deref(), Some("1000482637777"));
        assert_eq!(episode_id("https://podcasts.apple.com/podcast/id1135137367?i=1000482637777").as_deref(), Some("1000482637777"));
        assert_eq!(episode_id("https://podcasts.apple.com/us/podcast/x/id1135137367"), None);
        assert_eq!(episode_id("https://podcasts.apple.com/us/podcast/x/id1?i=12a"), None);
    }
}
