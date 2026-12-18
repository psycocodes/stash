//! Spreaker podcast episodes and shows (`spreaker.com/episode/<slug>--<id>`,
//! `api.spreaker.com/episode/<id>`, `spreaker.com/podcast/<slug>--<showid>`, and legacy
//! `/user/<u>/<slug>` episode pages when still served by the site).
//!
//! Public episode metadata and audio URLs come from `api.spreaker.com/v2/episodes/<id>`, and
//! shows are expanded as playlists via `api.spreaker.com/v2/shows/<id>/episodes?limit=100`
//! following `next_url`. Only public audio (MP3) is supported; private or login-gated items
//! and unrecorded live broadcasts fail with an error.
//!
//! Independent implementation; yt-dlp's `spreaker.py` (Unlicense) was read for URL shapes and
//! API field names. Verified live on 2026-12-15 with episode `77049027` (`v2/episodes/77049027`
//! returned `duration` in ms, `download_url`, `playback_url`, `image_original_url`, `show`,
//! `author`; both `download.mp3` and `play.mp3` redirected 302 -> 302 -> 200 on CloudFront),
//! episode `12534508` (`v2/episodes/12534508` 200; `api.spreaker.com/episode/77049027` answered
//! 404 directly, so `api.spreaker.com/episode/<id>` is routed through `/v2/episodes/<id>`), and
//! shows `5918323` and `4652058` (`v2/shows/<id>` and `v2/shows/<id>/episodes?limit=100`
//! paginated via `next_url` until `next_url: null`). Legacy `/user/<u>/<slug>` resolution via
//! HTML redirect/canonical lookup is UNVERIFIED against a live legacy link (tested legacy paths
//! answered 404 on 2026-12-15).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use regex::Regex;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::LazyLock;

pub const NAME: &str = "spreaker";

const API: &str = "https://api.spreaker.com/v2";
const MAX_PLAYLIST_PAGES: usize = 500;

static HTML_EPISODE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"https?://(?:www\.|m\.)?spreaker\.com/episode/[^/?#\s<>]+--(\d+)").expect("valid regex")
});
static HTML_EPISODE_API: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"https?://api\.spreaker\.com/v2/episodes/(\d+)").expect("valid regex"));
static HTML_EPISODE_JSON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""episode_id"\s*:\s*(\d+)"#).expect("valid regex"));
static HTML_SHOW_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"https?://(?:www\.|m\.)?spreaker\.com/podcast/[^/?#\s<>]+--(\d+)").expect("valid regex")
});

pub fn matches(host: &str) -> bool {
    matches!(host, "spreaker.com" | "www.spreaker.com" | "m.spreaker.com" | "api.spreaker.com")
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn trailing_id(seg: &str) -> Option<String> {
    if all_digits(seg) {
        return Some(seg.to_string());
    }
    let (_, id) = seg.rsplit_once("--")?;
    all_digits(id).then(|| id.to_string())
}

/// Numeric episode id from `/episode/<slug>--<id>`, `/episode/<id>`,
/// `api.spreaker.com/episode/<id>`, `api.spreaker.com/download/episode/<id>/...`, or
/// `api.spreaker.com/v2/episodes/<id>`.
pub(crate) fn episode_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if host == "api.spreaker.com" {
        match segs.as_slice() {
            ["episode", id] if all_digits(id) => Some((*id).to_string()),
            ["download", "episode", id, ..] if all_digits(id) => Some((*id).to_string()),
            ["v2", "episodes", id] | ["v2", "episodes", id, "download.mp3" | "play.mp3"] if all_digits(id) => {
                Some((*id).to_string())
            }
            _ => None,
        }
    } else {
        match segs.as_slice() {
            ["episode", seg] => trailing_id(seg),
            _ => None,
        }
    }
}

/// Numeric show id from `/podcast/<slug>--<id>`, `/show/<id>(/episodes(/feed))`,
/// `api.spreaker.com/show/<id>`, or `api.spreaker.com/v2/shows/<id>(/episodes)`.
pub(crate) fn show_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if host == "api.spreaker.com" {
        match segs.as_slice() {
            ["show", id] | ["show", id, "episodes"] if all_digits(id) => Some((*id).to_string()),
            ["v2", "shows", id] | ["v2", "shows", id, "episodes"] if all_digits(id) => Some((*id).to_string()),
            _ => None,
        }
    } else {
        match segs.as_slice() {
            ["podcast", seg] | ["podcast", seg, "episodes"] => trailing_id(seg),
            ["show", seg] | ["show", seg, "episodes"] | ["show", seg, "episodes", "feed"] => trailing_id(seg),
            _ => None,
        }
    }
}

/// Older `/user/<user>/<episode-slug>` links without an inline numeric id.
fn is_legacy_user_episode(url: &str) -> bool {
    let Ok(u) = url::Url::parse(url) else { return false };
    let Some(host) = u.host_str().map(str::to_ascii_lowercase) else { return false };
    if !matches(&host) || host == "api.spreaker.com" {
        return false;
    }
    let segs: Vec<&str> = u.path_segments().map(|p| p.filter(|s| !s.is_empty()).collect()).unwrap_or_default();
    matches!(segs.as_slice(), ["user", user, slug] if !user.is_empty() && !slug.is_empty())
}

fn api_get(http: &Http, url: &str) -> Result<Value, String> {
    let page = http.get(url, &[("Accept", "application/json")])?;
    let json = serde_json::from_str::<Value>(&page.body);
    if page.status >= 400 {
        if let Ok(ref v) = json {
            if let Some(msg) = v.pointer("/response/error/messages/0").and_then(Value::as_str) {
                return Err(format!("Spreaker error (HTTP {}): {msg}", page.status));
            }
        }
        return Err(match page.status {
            401 | 403 => "This Spreaker episode or show is private or requires sign-in".into(),
            404 => "Spreaker says this episode or show does not exist".into(),
            s => format!("Spreaker answered HTTP {s}"),
        });
    }
    let v = json.map_err(|e| format!("invalid JSON from Spreaker: {e}"))?;
    if let Some(msg) = v.pointer("/response/error/messages/0").and_then(Value::as_str) {
        return Err(format!("Spreaker error: {msg}"));
    }
    Ok(v)
}

fn extract_episode(http: &Http, id: &str, webpage_url: &str) -> Result<Extracted, String> {
    let data = api_get(http, &format!("{API}/episodes/{id}"))?;
    let ep = &data["response"]["episode"];
    if ep.is_null() {
        return Err("Spreaker returned no episode metadata".into());
    }
    let stream = ep["download_url"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| ep["playback_url"].as_str().filter(|s| !s.is_empty()))
        .ok_or_else(|| {
            if ep["type"].as_str() == Some("LIVE") {
                "Spreaker live broadcasts cannot be downloaded until recorded".to_string()
            } else {
                "This Spreaker episode has no downloadable audio".to_string()
            }
        })?;

    let ep_id = ep["episode_id"].as_u64().map(|n| n.to_string()).unwrap_or_else(|| id.to_string());
    let title = ep["title"].as_str().map(str::trim).filter(|s| !s.is_empty()).unwrap_or("Spreaker episode").to_string();
    let uploader = ep
        .pointer("/show/title")
        .and_then(Value::as_str)
        .or_else(|| ep.pointer("/author/fullname").and_then(Value::as_str))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let duration = ep["duration"]
        .as_u64()
        .or_else(|| ep["length"].as_u64())
        .map(|ms| (ms + 500) / 1000)
        .or_else(|| ep["duration"].as_f64().map(|ms| (ms / 1000.0).round() as u64));
    let thumbnail = ep["image_original_url"]
        .as_str()
        .or_else(|| ep["image_url"].as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let canonical = ep["site_url"].as_str().filter(|s| !s.is_empty()).unwrap_or(webpage_url).to_string();

    Ok(Extracted::Media(Media {
        id: ep_id,
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url: canonical,
        thumbnail,
        formats: vec![file_format("mp3", stream, "mp3")],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn extract_show(http: &Http, id: &str) -> Result<Extracted, String> {
    let show_meta = api_get(http, &format!("{API}/shows/{id}"))?;
    let show_title = show_meta
        .pointer("/response/show/title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("Spreaker show {id}"));

    let mut entries = Vec::new();
    let mut seen_pages = HashSet::new();
    let mut next = Some(format!("{API}/shows/{id}/episodes?limit=100"));

    while let Some(page_url) = next.take() {
        if !seen_pages.insert(page_url.clone()) || seen_pages.len() > MAX_PLAYLIST_PAGES {
            break;
        }
        let page = api_get(http, &page_url)?;
        for item in page["response"]["items"].as_array().into_iter().flatten() {
            let ep_id = item["episode_id"]
                .as_u64()
                .map(|n| n.to_string())
                .or_else(|| item["episode_id"].as_str().filter(|s| !s.is_empty()).map(str::to_string));
            let ep_url = item["site_url"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or_else(|| ep_id.as_ref().map(|eid| format!("{API}/episodes/{eid}")));
            let Some(url) = ep_url else { continue };
            let title = item["title"].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            entries.push(PlaylistEntry { kind: None, url, title, thumbnail: None, duration: None });
        }
        next = page["response"]["next_url"].as_str().filter(|s| !s.is_empty()).map(str::to_string);
    }

    if entries.is_empty() {
        return Err("This Spreaker show has no public episodes".into());
    }

    Ok(Extracted::Playlist(Playlist { id: id.to_string(), title: show_title, extractor: NAME.into(), entries, thumbnail: None }))
}

fn resolve_legacy_user_link(http: &Http, url: &str) -> Result<Extracted, String> {
    let page = http.get(url, &[("Accept", "text/html")])?;
    if page.status >= 400 {
        return Err(format!("Spreaker answered HTTP {} for this link", page.status));
    }
    if let Some(id) = episode_id(&page.final_url) {
        return extract_episode(http, &id, &page.final_url);
    }
    if let Some(id) = show_id(&page.final_url) {
        return extract_show(http, &id);
    }
    if let Some(id) = HTML_EPISODE_URL
        .captures(&page.body)
        .or_else(|| HTML_EPISODE_API.captures(&page.body))
        .or_else(|| HTML_EPISODE_JSON.captures(&page.body))
        .map(|c| c[1].to_string())
    {
        return extract_episode(http, &id, url);
    }
    if let Some(id) = HTML_SHOW_URL.captures(&page.body).map(|c| c[1].to_string()) {
        return extract_show(http, &id);
    }
    Err("Could not find a Spreaker episode on this page".into())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    if let Some(id) = episode_id(url) {
        return extract_episode(http, &id, url);
    }
    if let Some(id) = show_id(url) {
        return extract_show(http, &id);
    }
    if is_legacy_user_episode(url) {
        return resolve_legacy_user_link(http, url);
    }
    Err("Unsupported Spreaker link: expected an episode (spreaker.com/episode/...--<id>) or podcast show (spreaker.com/podcast/...--<id>)".into())
}

#[cfg(test)]
mod tests {
    use super::{episode_id, is_legacy_user_episode, matches, show_id};

    #[test]
    fn hosts() {
        assert!(matches("spreaker.com"));
        assert!(matches("www.spreaker.com"));
        assert!(matches("m.spreaker.com"));
        assert!(matches("api.spreaker.com"));
        assert!(!matches("spreaker.com.example.org"));
    }

    #[test]
    fn episode_ids() {
        assert_eq!(
            episode_id("https://www.spreaker.com/episode/grunge-music-origins-the-raw-sound-that-defined-a-generation--60269615").as_deref(),
            Some("60269615")
        );
        assert_eq!(episode_id("https://www.spreaker.com/episode/60269615/").as_deref(), Some("60269615"));
        assert_eq!(episode_id("https://api.spreaker.com/episode/12534508").as_deref(), Some("12534508"));
        assert_eq!(
            episode_id("https://api.spreaker.com/download/episode/12534508/swm_ep15.mp3").as_deref(),
            Some("12534508")
        );
        assert_eq!(episode_id("https://api.spreaker.com/v2/episodes/77049027").as_deref(), Some("77049027"));
        assert_eq!(episode_id("https://api.spreaker.com/v2/episodes/77049027/download.mp3").as_deref(), Some("77049027"));
        assert_eq!(episode_id("https://www.spreaker.com/episode/missing-double-dash-2024"), None);
        assert_eq!(episode_id("https://www.spreaker.com/podcast/health-wealth--5918323"), None);
    }

    #[test]
    fn show_ids() {
        assert_eq!(show_id("https://www.spreaker.com/podcast/health-wealth--5918323").as_deref(), Some("5918323"));
        assert_eq!(show_id("https://www.spreaker.com/podcast/health-wealth--5918323/episodes").as_deref(), Some("5918323"));
        assert_eq!(show_id("https://www.spreaker.com/show/5887186/episodes/feed").as_deref(), Some("5887186"));
        assert_eq!(show_id("https://api.spreaker.com/show/4652058").as_deref(), Some("4652058"));
        assert_eq!(show_id("https://api.spreaker.com/v2/shows/5918323/episodes?limit=100").as_deref(), Some("5918323"));
        assert_eq!(show_id("https://www.spreaker.com/episode/ep--12534508"), None);
    }

    #[test]
    fn legacy_user_links() {
        assert!(is_legacy_user_episode("https://www.spreaker.com/user/swm/ep-15-music-marketing"));
        assert!(!is_legacy_user_episode("https://www.spreaker.com/user/swm--9780658"));
        assert!(!is_legacy_user_episode("https://api.spreaker.com/user/swm/ep-15"));
    }
}
