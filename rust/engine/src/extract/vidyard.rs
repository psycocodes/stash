//! Vidyard videos by id, through the player JSON that play.vidyard.com serves to its own player
//! (`play.vidyard.com/player/<id>.json`). Accepts `share.vidyard.com/watch/<id>`,
//! `<account>.vidyard.com/watch/<id>` (hubs), `embed|share.vidyard.com/share/<id>`,
//! `play.vidyard.com/<id>` and `play.vidyard.com/player/<id>`.
//! Formats: the 'auto' HLS master and the MP4 renditions; both are sent with the play.vidyard.com Referer.
//!
//! Independent implementation; yt-dlp's `vidyard.py` (Unlicense) was read for the endpoint, the
//! format sources and the embed regex. Verified live on 2026-12-15 with a public share link.
//! Not handled: multi-chapter videos (refused for now), captions, chapter markers.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "vidyard";

const REFERER: &str = "https://play.vidyard.com/";

/// `watch|share|player/<id>` on any Vidyard host, or a bare `/<id>` (checked against the host in `video_id`).
static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:(watch|share|player)/)?([\w-]+)(?:/type/\w+)?/?$").unwrap());
/// Iframes and scripts that load play.vidyard.com/<id> (the thumbnail-named script carries the id too).
static EMBED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?:<iframe[^>]*\ssrc|<script[^>]*\ssrc)=["'](?:https?:)?//(?:play\.vidyard\.com|embed\.vidyard\.com/share)/([\w-]+)"#).unwrap());

pub fn matches(host: &str) -> bool {
    host == "vidyard.com" || host.ends_with(".vidyard.com")
}

/// Canonical `play.vidyard.com/<id>` URLs for the Vidyard players on a page.
pub fn find_embeds(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for c in EMBED.captures_iter(html) {
        if &c[1] == "embed" {
            continue; // play.vidyard.com/embed/v4.js is the loader script, not a video
        }
        let url = format!("https://play.vidyard.com/{}", &c[1]);
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?;
    let c = PATH.captures(u.path())?;
    // A bare /<id> only means a video on the player host; other vidyard.com pages have words in their paths.
    let bare = c.get(1).is_none();
    (matches(host) && (!bare || host == "play.vidyard.com")).then(|| c[2].to_string())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url)
        .ok_or_else(|| format!("Unsupported Vidyard link: {url}. Use share.vidyard.com/watch/<id> or play.vidyard.com/<id>"))?;
    let page = http
        .get_json(&format!("https://play.vidyard.com/player/{id}.json"), &[("Referer", REFERER), ("Accept", "application/json")])
        .map_err(|_| format!("Vidyard has no video {id}"))?;
    let ch = match page["payload"]["chapters"].as_array().map(Vec::as_slice) {
        Some([only]) => only,
        Some([_, _, ..]) => return Err("Vidyard videos with several chapters are not supported yet".into()),
        _ => return Err(format!("Vidyard gave no video for {id}")),
    };
    let referer = vec![("Referer".to_string(), REFERER.to_string())];
    let mut formats: Vec<Format> = Vec::new();
    // The 'auto' master lets the downloader pick a rendition; the MP4 renditions follow.
    if let Some(master) = ch["sources"]["hls"]
        .as_array()
        .and_then(|l| l.iter().find(|v| v["profile"] == "auto"))
        .and_then(|v| v["url"].as_str())
    {
        formats.push(Format { headers: referer.clone(), ..hls_format(master) });
    }
    for v in ch["sources"]["mp4"].as_array().into_iter().flatten() {
        let (Some(file), Some(profile)) = (v["url"].as_str(), v["profile"].as_str()) else {
            continue;
        };
        let mut f = file_format(profile, file, "mp4");
        f.height = profile.trim_end_matches('p').parse().ok();
        f.headers = referer.clone();
        formats.push(f);
    }
    if formats.is_empty() {
        return Err(format!("Vidyard has no playable file for {id}"));
    }
    let subtitles = ch["captions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let url = c["vttUrl"].as_str().filter(|u| u.starts_with("https://"))?;
            let lang = c["language"].as_str().filter(|l| !l.is_empty()).unwrap_or("und").to_string();
            Some(Subtitle { name: c["name"].as_str().unwrap_or(&lang).to_string(), lang, url: url.into(), ext: "vtt".into(), auto: false })
        })
        .collect();
    let duration = ch["milliseconds"].as_f64().map(|ms| (ms / 1000.0) as u64).or(ch["seconds"].as_u64());
    let title = ch["name"].as_str().map(str::trim).filter(|t| !t.is_empty()).unwrap_or(id.as_str()).to_string();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title,
        uploader: None,
        duration,
        extractor: NAME.into(),
        webpage_url: format!("https://share.vidyard.com/watch/{id}"),
        thumbnail: ch.pointer("/thumbnailUrls/normal").and_then(|t| t.as_str()).map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{find_embeds, video_id};

    #[test]
    fn ids() {
        assert_eq!(video_id("https://share.vidyard.com/watch/PaQzDAT1h8JqB8ivEu2j6Y?custom_id=").as_deref(), Some("PaQzDAT1h8JqB8ivEu2j6Y"));
        assert_eq!(video_id("https://vyexample03.hubs.vidyard.com/watch/oTDMPlUv--51Th455G5u7Q").as_deref(), Some("oTDMPlUv--51Th455G5u7Q"));
        assert_eq!(video_id("https://embed.vidyard.com/share/PaQzDAT1h8JqB8ivEu2j6Y").as_deref(), Some("PaQzDAT1h8JqB8ivEu2j6Y"));
        assert_eq!(video_id("https://play.vidyard.com/player/PaQzDAT1h8JqB8ivEu2j6Y").as_deref(), Some("PaQzDAT1h8JqB8ivEu2j6Y"));
        assert_eq!(video_id("https://play.vidyard.com/qhMAu5A76GZVrFzOPgSf9A/type/standalone").as_deref(), Some("qhMAu5A76GZVrFzOPgSf9A"));
        assert_eq!(video_id("https://play.vidyard.com/PaQzDAT1h8JqB8ivEu2j6Y").as_deref(), Some("PaQzDAT1h8JqB8ivEu2j6Y"));
        assert_eq!(video_id("https://www.vidyard.com/blog"), None);
    }

    #[test]
    fn embeds() {
        let html = r#"<iframe src="https://play.vidyard.com/PaQzDAT1h8JqB8ivEu2j6Y.html?autoplay=0"></iframe><script class='vidyard-player-embed' src='https://play.vidyard.com/embed/v4.js'></script>"#;
        assert_eq!(find_embeds(html), vec!["https://play.vidyard.com/PaQzDAT1h8JqB8ivEu2j6Y"]);
    }

    #[test]
    fn share_iframe_embed() {
        let html = r#"<iframe src="https://embed.vidyard.com/share/oTDMPlUv--51Th455G5u7Q" width=640></iframe>"#;
        assert_eq!(super::find_embeds(html), vec!["https://play.vidyard.com/oTDMPlUv--51Th455G5u7Q"]);
    }
}
