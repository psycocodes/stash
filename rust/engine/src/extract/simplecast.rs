//! Simplecast podcast episodes and shows: `api.simplecast.com/episodes/<uuid>`,
//! `player.simplecast.com/<uuid>`, `<show>.simplecast.com/episodes/<slug>` and a show's own
//! subdomain (`<show>.simplecast.com`, expanded as a playlist of its first page, 100 episodes).
//!
//! All of it comes from Simplecast's public JSON API: an episode's `audio_file.url` (else
//! `enclosure_url`) is the published MP3 on `cdn.simplecast.com`. Subdomain links are resolved with
//! the API's own `episodes/search` and `sites/search` calls. `cdn.`, `embed.`, `feeds.` hosts are
//! not claimed, so direct audio links keep going to the generic extractor.
//!
//! Independent implementation; yt-dlp's `simplecast.py` (Unlicense) was read for the API calls and
//! field names. Verified live on 2026-12-16: episode, subdomain-episode and show calls answered
//! 200 JSON for the RE:BIND.io podcast; see the round-7 E4 report for the download check.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use serde_json::Value;
use ytdlp_utils::determine_ext;

pub const NAME: &str = "simplecast";

const API: &str = "https://api.simplecast.com";
const FORM: &[(&str, &str)] = &[("Content-Type", "application/x-www-form-urlencoded")];

/// `api.`, `player.` and show subdomains; not the CDN, embed or feed hosts.
pub fn matches(host: &str) -> bool {
    host.strip_suffix(".simplecast.com")
        .is_some_and(|s| !s.is_empty() && !s.contains('.') && !matches!(s, "cdn" | "embed" | "feeds" | "www"))
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    /// `api.simplecast.com/episodes/<uuid>`, `player.simplecast.com/<uuid>`
    Episode(String),
    /// `<show>.simplecast.com/episodes/<slug>`
    SiteEpisode,
    /// `<show>.simplecast.com`, `/episodes`
    Show,
}

fn is_uuid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.len() == 5
        && parts.iter().zip([8, 4, 4, 4, 12]).all(|(p, n)| p.len() == n && p.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match (host.as_str(), segs.as_slice()) {
        ("api.simplecast.com", ["episodes", id]) | ("player.simplecast.com", [id]) => {
            is_uuid(id).then(|| Target::Episode((*id).to_ascii_lowercase()))
        }
        ("api.simplecast.com" | "player.simplecast.com", _) => None,
        (_, ["episodes", _]) => Some(Target::SiteEpisode),
        (_, [] | ["episodes"]) => Some(Target::Show),
        _ => None,
    }
}

fn str_of(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn parse_episode(ep: &Value) -> Result<Media, String> {
    let id = str_of(&ep["id"]).ok_or("Simplecast gave no episode id")?;
    let audio = str_of(&ep["audio_file"]["url"])
        .or_else(|| str_of(&ep["audio_file_url"]))
        .or_else(|| str_of(&ep["enclosure_url"]))
        .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
        .ok_or("This Simplecast episode has no public audio")?;
    let ext = determine_ext(&audio, "mp3").to_ascii_lowercase();
    Ok(Media {
        title: str_of(&ep["title"]).unwrap_or_else(|| id.clone()),
        uploader: str_of(&ep["podcast"]["title"]),
        duration: ep["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: str_of(&ep["episode_url"]).unwrap_or_else(|| format!("{API}/episodes/{id}")),
        thumbnail: str_of(&ep["image_url"]),
        formats: vec![file_format("audio", &audio, &ext)],
        subtitles: vec![],
        filename: None, live: false,
        id,
    })
}

fn parse_show(site: &Value, episodes: &Value) -> Result<Playlist, String> {
    let id = str_of(&site["podcast"]["id"]).ok_or("Simplecast gave no show id")?;
    let entries: Vec<PlaylistEntry> = episodes["collection"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            Some(PlaylistEntry { kind: None, url: format!("{API}/episodes/{}", str_of(&e["id"])?), title: str_of(&e["title"]), thumbnail: None, duration: None })
        })
        .collect();
    if entries.is_empty() {
        return Err("This Simplecast show has no public episodes".into());
    }
    Ok(Playlist { title: str_of(&site["podcast"]["title"]).unwrap_or_else(|| id.clone()), id, extractor: NAME.into(), entries, thumbnail: None })
}

/// `GET`/`POST` an API path and parse the JSON, turning Simplecast's error answers into messages.
fn api(http: &Http, url: &str, form: Option<&str>) -> Result<Value, String> {
    let page = match form {
        Some(body) => http.post(url, FORM, body)?,
        None => http.get(url, &[("Accept", "application/json")])?,
    };
    let v: Value = serde_json::from_str(&page.body).unwrap_or(Value::Null);
    if page.status >= 400 {
        let msg = str_of(&v["error_message"]).unwrap_or_else(|| format!("HTTP {}", page.status));
        return Err(format!("Simplecast: {msg}"));
    }
    if v.is_null() {
        return Err("Simplecast answered with something that is not JSON".into());
    }
    Ok(v)
}

fn search(http: &Http, resource: &str, url: &str) -> Result<Value, String> {
    let body = url::form_urlencoded::Serializer::new(String::new()).append_pair("url", url).finish();
    api(http, &format!("{API}/{resource}/search"), Some(&body))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match parse_target(url).ok_or(
        "Unsupported Simplecast link: expected an episode (api.simplecast.com/episodes/<id>, player.simplecast.com/<id>, <show>.simplecast.com/episodes/<slug>) or a show (<show>.simplecast.com)",
    )? {
        Target::Episode(id) => parse_episode(&api(http, &format!("{API}/episodes/{id}"), None)?).map(Extracted::Media),
        Target::SiteEpisode => parse_episode(&search(http, "episodes", url)?).map(Extracted::Media),
        Target::Show => {
            let site = search(http, "sites", url)?;
            let pod = str_of(&site["podcast"]["id"]).ok_or("Simplecast gave no show id")?;
            let episodes = api(http, &format!("{API}/podcasts/{pod}/episodes?limit=100"), None)?;
            parse_show(&site, &episodes).map(Extracted::Playlist)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{matches, parse_episode, parse_show, parse_target, Target};
    use serde_json::json;

    const ID: &str = "b6dc49a2-9404-4853-9aa9-9cfc097be876";

    #[test]
    fn hosts() {
        assert!(matches("api.simplecast.com"));
        assert!(matches("player.simplecast.com"));
        assert!(matches("the-re-bind-io-podcast.simplecast.com"));
        assert!(!matches("cdn.simplecast.com")); // the MP3s themselves: generic
        assert!(!matches("embed.simplecast.com"));
        assert!(!matches("feeds.simplecast.com"));
        assert!(!matches("simplecast.com"));
        assert!(!matches("a.b.simplecast.com"));
        assert!(!matches("simplecast.com.example.org"));
    }

    #[test]
    fn targets() {
        let ep = Some(Target::Episode(ID.into()));
        assert_eq!(parse_target(&format!("https://api.simplecast.com/episodes/{ID}")), ep);
        assert_eq!(parse_target(&format!("https://player.simplecast.com/{}", ID.to_uppercase())), ep);
        assert_eq!(parse_target("https://api.simplecast.com/episodes/not-a-uuid"), None);
        assert_eq!(parse_target("https://api.simplecast.com/podcasts"), None);
        assert_eq!(parse_target("https://show.simplecast.com/episodes/some-slug"), Some(Target::SiteEpisode));
        assert_eq!(parse_target("https://show.simplecast.com"), Some(Target::Show));
        assert_eq!(parse_target("https://show.simplecast.com/episodes"), Some(Target::Show));
        assert_eq!(parse_target("https://show.simplecast.com/about"), None);
        assert_eq!(parse_target("https://cdn.simplecast.com/audio/a/b.mp3"), None);
    }

    #[test]
    fn episode() {
        let ep = json!({
            "id": ID, "title": "Errant Signal ", "duration": 5343, "image_url": null,
            "episode_url": "https://the-re-bind-io-podcast.simplecast.com/episodes/errant-signal-UID8jZvg",
            "podcast": {"title": "The RE:BIND.io Podcast"},
            "audio_file": {"url": "https://cdn.simplecast.com/audio/07d28d/x/episode-1.mp3", "size": 85491562},
            "enclosure_url": "https://cdn.simplecast.com/audio/other.mp3"
        });
        let m = parse_episode(&ep).unwrap();
        assert_eq!((m.id.as_str(), m.title.as_str(), m.duration), (ID, "Errant Signal", Some(5343)));
        assert_eq!(m.uploader.as_deref(), Some("The RE:BIND.io Podcast"));
        assert_eq!(m.formats[0].url, "https://cdn.simplecast.com/audio/07d28d/x/episode-1.mp3");
        assert_eq!(m.formats[0].ext, "mp3");
        assert!(m.thumbnail.is_none());
        // Falls back to the enclosure; no audio at all is an error.
        let m = parse_episode(&json!({"id": ID, "title": "t", "audio_file": null, "enclosure_url": "https://cdn.simplecast.com/a.mp3"})).unwrap();
        assert_eq!(m.formats[0].url, "https://cdn.simplecast.com/a.mp3");
        assert!(parse_episode(&json!({"id": ID, "title": "t"})).is_err());
    }

    #[test]
    fn show() {
        let site = json!({"podcast": {"id": "p1", "title": "The Show"}});
        let eps = json!({"collection": [{"id": "e1", "title": "One"}, {"title": "no id"}, {"id": "e2", "title": "Two"}]});
        let p = parse_show(&site, &eps).unwrap();
        assert_eq!((p.id.as_str(), p.title.as_str()), ("p1", "The Show"));
        assert_eq!(p.entries.len(), 2);
        assert_eq!(p.entries[1].url, "https://api.simplecast.com/episodes/e2");
        assert!(parse_show(&site, &json!({"collection": []})).is_err());
    }
}
