//! Art19 podcast episodes: `art19.com/shows/<show>/episodes/<uuid>` and the public audio link
//! `rss.art19.com/episodes/<uuid>.mp3`. Shows are not supported.
//!
//! The audio is always `rss.art19.com/episodes/<uuid>.mp3` (it redirects to Art19's CDN). Title and
//! release state come from `art19.com/episodes/<uuid>` (`Accept: application/vnd.art19.v0+json`),
//! duration, show name and cover from `rss.art19.com/episodes/<uuid>.json`, which redirects to
//! `/external/episodes/<uuid>.json`. Premium (subscriber) episodes fail with a clear error.
//!
//! Independent implementation; yt-dlp's `art19.py` (Unlicense) was read for the two metadata
//! endpoints. Its `content.media` entries point at segment lists, not files, so they are not used.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;

pub const NAME: &str = "art19";

const PLAYER_JSON: &[(&str, &str)] = &[("Accept", "application/vnd.art19.v0+json")];

/// The site and its audio-link host; the CDN (`content.production.cdn.art19.com`) is not claimed.
pub fn matches(host: &str) -> bool {
    matches!(host, "art19.com" | "www.art19.com" | "rss.art19.com")
}

fn is_uuid(s: &str) -> bool {
    let compact: String = s.chars().filter(|c| *c != '-').collect();
    compact.len() == 32 && compact.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The episode UUID, lower-cased, from either link shape.
fn episode_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let id = match (host.as_str(), segs.as_slice()) {
        ("rss.art19.com", ["episodes", f]) => f.strip_suffix(".mp3")?,
        ("art19.com" | "www.art19.com", ["shows", _, "episodes", id]) => id,
        _ => return None,
    };
    is_uuid(id).then(|| id.to_ascii_lowercase())
}

fn str_of(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

/// Combine the player and RSS metadata documents (either may be `Null`).
fn parse_episode(id: &str, player: &Value, rss: &Value) -> Result<Media, String> {
    let ep = &player["episode"];
    let content = &rss["content"];
    if str_of(&ep["premium_status"]).is_some_and(|s| s != "inactive") {
        return Err("This Art19 episode is for subscribers only; only public episodes are supported".into());
    }
    let title = str_of(&ep["title"]).or_else(|| str_of(&content["episode_title"])).ok_or("Art19 gave no data for this episode")?;
    let audio = format!("https://rss.art19.com/episodes/{id}.mp3");
    Ok(Media {
        id: id.to_string(),
        title,
        uploader: str_of(&content["series_title"]),
        duration: content["duration"].as_f64().filter(|d| *d >= 0.0).map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: format!("https://art19.com/episodes/{id}"),
        thumbnail: str_of(&content["cover_image"]),
        formats: vec![file_format("audio", &audio, "mp3")],
        subtitles: vec![],
        filename: None, live: false,
    })
}

fn json_or_null(http: &Http, url: &str, headers: &[(&str, &str)]) -> Value {
    http.get(url, headers).ok().filter(|p| p.status < 400).and_then(|p| serde_json::from_str(&p.body).ok()).unwrap_or(Value::Null)
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = episode_id(url).ok_or(
        "Unsupported Art19 link: expected an episode (art19.com/shows/<show>/episodes/<id> or rss.art19.com/episodes/<id>.mp3); shows are not supported",
    )?;
    let player = json_or_null(http, &format!("https://art19.com/episodes/{id}"), PLAYER_JSON);
    let rss = json_or_null(http, &format!("https://rss.art19.com/episodes/{id}.json"), &[("Accept", "application/json")]);
    if player.is_null() && rss.is_null() {
        return Err("Art19 has no public episode with this id".into());
    }
    parse_episode(&id, &player, &rss).map(Extracted::Media)
}

#[cfg(test)]
mod tests {
    use super::{episode_id, matches, parse_episode};
    use serde_json::{json, Value};

    const ID: &str = "5ba1413c-48b8-472b-9cc3-cfd952340bdb";

    #[test]
    fn hosts() {
        assert!(matches("art19.com") && matches("www.art19.com") && matches("rss.art19.com"));
        assert!(!matches("content.production.cdn.art19.com")); // direct CDN files: generic
        assert!(!matches("art19.com.example.org"));
    }

    #[test]
    fn ids() {
        let some = Some(ID.to_string());
        assert_eq!(episode_id(&format!("https://rss.art19.com/episodes/{ID}.mp3")), some);
        assert_eq!(episode_id(&format!("https://www.art19.com/shows/the-daily-briefing/episodes/{}", ID.to_uppercase())), some);
        assert_eq!(episode_id("https://art19.com/shows/x/episodes/5ba1413c48b8472b9cc3cfd952340bdb"), Some("5ba1413c48b8472b9cc3cfd952340bdb".into()));
        assert_eq!(episode_id("https://art19.com/shows/the-daily-briefing"), None);
        assert_eq!(episode_id("https://rss.art19.com/the-daily-briefing"), None);
        assert_eq!(episode_id(&format!("https://rss.art19.com/episodes/{ID}.json")), None);
    }

    #[test]
    fn episode() {
        let player = json!({"episode": {"title": "Why Did DeSantis Drop Out?", "premium_status": "inactive"}});
        let rss = json!({"content": {"series_title": "The Daily Briefing", "duration": 527.4, "cover_image": "https://c.example/i.jpeg"}});
        let m = parse_episode(ID, &player, &rss).unwrap();
        assert_eq!(m.title, "Why Did DeSantis Drop Out?");
        assert_eq!((m.uploader.as_deref(), m.duration), (Some("The Daily Briefing"), Some(527)));
        assert_eq!(m.formats[0].url, format!("https://rss.art19.com/episodes/{ID}.mp3"));
        // RSS alone is enough for a title; neither is an error; premium is refused.
        let m = parse_episode(ID, &Value::Null, &json!({"content": {"episode_title": "T"}})).unwrap();
        assert_eq!(m.title, "T");
        assert!(parse_episode(ID, &Value::Null, &Value::Null).is_err());
        assert!(parse_episode(ID, &json!({"episode": {"title": "t", "premium_status": "active"}}), &Value::Null).is_err());
    }
}
