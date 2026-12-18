//! iHeartRadio podcasts: episodes (`iheart.com/podcast/<show>-<id>/episode/<title>-<id>`) and shows
//! (`iheart.com/podcast/<show>-<id>`, also on `iheartpodcastnetwork.com`; a show becomes a playlist of its
//! episodes). The public podcast API at `api.iheart.com/api/v3/podcast` gives each episode's `mediaUrl`,
//! the published MP3. Live radio stations are not supported (they are limited to the US, Canada and
//! Australia and need the app's session).
//!
//! Independent implementation; yt-dlp's `iheart.py` (Unlicense) was read for the endpoints.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "iheartradio";

const API: &str = "https://api.iheart.com/api/v3/podcast";
/// A show lists at most this many episodes (the API takes any limit; this bounds one response).
const MAX_EPISODES: usize = 2000;

static EPISODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/podcast/[^/]+/episode/[^/?#]*?-?(\d+)/?$").unwrap());
static SHOW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/podcast/[^/?#]+-(\d+)/?$").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "iheart.com" | "www.iheart.com" | "iheartpodcastnetwork.com" | "www.iheartpodcastnetwork.com")
}

#[derive(Debug, PartialEq)]
enum Kind {
    Episode(String),
    Show(String),
}

fn kind(url: &str) -> Result<Kind, String> {
    let u = url::Url::parse(url).map_err(|_| format!("Not an iHeart link: {url}"))?;
    let path = u.path();
    if let Some(c) = EPISODE.captures(path) {
        return Ok(Kind::Episode(c[1].to_string()));
    }
    if let Some(c) = SHOW.captures(path) {
        return Ok(Kind::Show(c[1].to_string()));
    }
    Err("Unsupported iHeart link: expected a podcast episode (iheart.com/podcast/<show>/episode/<title>-<id>) or a podcast (iheart.com/podcast/<show>-<id>); live radio is not supported".into())
}

fn episode_media(e: &Value, page: &str) -> Result<Media, String> {
    let id = e["id"].as_u64().map(|n| n.to_string()).or_else(|| e["id"].as_str().map(str::to_string)).ok_or("iHeart episode has no id")?;
    let media_url = e["mediaUrl"].as_str().filter(|u| u.starts_with("http")).ok_or("This iHeart episode has no downloadable audio")?;
    let mime = e["mimeTypes"][0].as_str().unwrap_or("audio/mpeg");
    let ext = if mime.contains("mp4") || mime.contains("m4a") || mime.contains("aac") { "m4a" } else { "mp3" };
    Ok(Media {
        id: id.clone(),
        title: e["title"].as_str().unwrap_or("iHeart episode").to_string(),
        uploader: None,
        duration: e["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: page.to_string(),
        thumbnail: e["imageUrl"].as_str().map(str::to_string),
        formats: vec![file_format(ext, media_url, ext)],
        subtitles: vec![],
        filename: None, live: false,
    })
}

/// The episode links of a show's `episodes` answer, each as a link `extract` resolves again.
fn show_entries(list: &Value, slug: &str) -> Vec<PlaylistEntry> {
    list["data"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|e| {
            let id = e["id"].as_u64()?;
            let slug = e["podcastSlug"].as_str().unwrap_or(slug);
            Some(PlaylistEntry { kind: None, url: format!("https://www.iheart.com/podcast/{slug}/episode/e-{id}"), title: e["title"].as_str().map(str::to_string), thumbnail: None, duration: None })
        })
        .take(MAX_EPISODES)
        .collect()
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match kind(url)? {
        Kind::Episode(id) => {
            let d = http.get_json(&format!("{API}/episodes/{id}"), &[]).map_err(|e| format!("iHeart did not return this episode ({e})"))?;
            Ok(Extracted::Media(episode_media(&d["episode"], url)?))
        }
        Kind::Show(id) => {
            let show = http.get_json(&format!("{API}/podcasts/{id}"), &[]).map_err(|e| format!("iHeart did not return this podcast ({e})"))?;
            let list = http.get_json(&format!("{API}/podcasts/{id}/episodes?limit={MAX_EPISODES}"), &[])?;
            let slug = show["slug"].as_str().unwrap_or("podcast");
            Ok(Extracted::Playlist(Playlist {
                title: show["title"].as_str().unwrap_or("iHeart podcast").to_string(),
                extractor: NAME.into(),
                entries: show_entries(&list, slug),
                id,
                thumbnail: None,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn links() {
        assert!(matches("www.iheart.com") && matches("iheartpodcastnetwork.com"));
        let ep = "https://www.iheart.com/podcast/105-behind-the-bastards-29236323/episode/part-one-alexander-lukashenko-the-dictator-70346499/?embed=true";
        assert_eq!(kind(ep), Ok(Kind::Episode("70346499".into())));
        assert_eq!(kind("https://www.iheart.com/podcast/1119-it-could-happen-here-30717896/"), Ok(Kind::Show("30717896".into())));
        assert_eq!(kind("https://www.iheartpodcastnetwork.com/podcast/105-stuff-you-should-know-26940277"), Ok(Kind::Show("26940277".into())));
        assert!(kind("https://www.iheart.com/live/kiis-1065-1469/").is_err());
    }

    #[test]
    fn episode() {
        let e = json!({"id": 70346499, "title": "Part One", "duration": 3826, "imageUrl": "https://i.iheart.com/x",
            "mediaUrl": "https://podtrac.com/pts/redirect.mp3/traffic.omny.fm/a.mp3", "mimeTypes": ["audio/mpeg"]});
        let m = episode_media(&e, "https://www.iheart.com/podcast/x/episode/y-70346499/").unwrap();
        assert_eq!((m.id.as_str(), m.duration, m.formats[0].ext.as_str()), ("70346499", Some(3826), "mp3"));
        assert!(episode_media(&json!({"id": 1}), "x").unwrap_err().contains("no downloadable"));
    }

    #[test]
    fn show() {
        let list = json!({"data": [
            {"id": 352268274, "title": "Frank Dux", "podcastSlug": "105-behind-the-bastards"},
            {"title": "no id"},
            {"id": 7, "title": "Seven"}]});
        let entries = show_entries(&list, "fallback");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].url, "https://www.iheart.com/podcast/105-behind-the-bastards/episode/e-352268274");
        assert_eq!(entries[1].url, "https://www.iheart.com/podcast/fallback/episode/e-7");
        assert_eq!(kind(&entries[0].url), Ok(Kind::Episode("352268274".into())));
    }
}
