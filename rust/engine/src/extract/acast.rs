//! Acast podcast episodes and shows: `shows.acast.com/<show>/episodes/<episode>`,
//! `www.acast.com/<show>/<episode>`, `embed.acast.com/<show>/<episode>`,
//! `play.acast.com/s/<show>/<episode>` (the episode is its slug or its id), and show links
//! (`acast.com/<show>`, `play.acast.com/s/<show>`) expanded as playlists.
//!
//! Metadata and the audio URL (`sphinx.acast.com/.../media.mp3`) come from Acast's public feeder
//! API, `feeder.acast.com/api/v1/shows/<show>[/episodes/<episode>]`. Premium episodes fail with a
//! clear error. Direct `sphinx.`/`open.acast.com` audio links are not claimed (generic saves them).
//!
//! Independent implementation; yt-dlp's `acast.py` (Unlicense) was read for the API calls and
//! field names. The generic extractor already saves single episode pages, but without the show's
//! duration and with the show name appended to the title, and it cannot expand a show.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry, first_thumbnail};
use serde_json::Value;
use ytdlp_utils::{clean_html, determine_ext};

pub const NAME: &str = "acast";

const FEEDER: &str = "https://feeder.acast.com/api/v1/shows";

pub fn matches(host: &str) -> bool {
    matches!(host, "acast.com" | "www.acast.com" | "shows.acast.com" | "embed.acast.com" | "play.acast.com")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Episode { show: String, episode: String },
    Show(String),
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    // `play.acast.com/s/<show>/<episode>` has a leading `s`; the other hosts start at the show.
    let segs = match (host.as_str(), segs.as_slice()) {
        ("play.acast.com", ["s", rest @ ..]) => rest,
        ("play.acast.com", _) => return None,
        (_, all) => all,
    };
    let own = |s: &str| s.to_string();
    match segs {
        [show] => Some(Target::Show(own(show))),
        [show, "episodes", episode] | [show, episode] => Some(Target::Episode { show: own(show), episode: own(episode) }),
        _ => None,
    }
}

fn str_of(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn parse_episode(ep: &Value) -> Result<Media, String> {
    if ep["premium"].as_bool() == Some(true) {
        return Err("This Acast episode is premium (subscribers only); only public episodes are supported".into());
    }
    let id = str_of(&ep["id"]).ok_or("Acast gave no episode id")?;
    let audio = str_of(&ep["url"]).filter(|u| u.starts_with("https://")).ok_or("This Acast episode has no public audio")?;
    let ext = determine_ext(&audio, "mp3").to_ascii_lowercase();
    Ok(Media {
        title: str_of(&ep["title"]).map(|t| clean_html(&t)).unwrap_or_else(|| id.clone()),
        uploader: str_of(&ep["show"]["title"]).or_else(|| str_of(&ep["show"]["author"])),
        duration: ep["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: str_of(&ep["link"]).unwrap_or_else(|| format!("https://play.acast.com/s/{id}")),
        thumbnail: str_of(&ep["image"]),
        formats: vec![file_format("audio", &audio, &ext)],
        subtitles: vec![],
        filename: None, live: false,
        id,
    })
}

fn parse_show(slug: &str, show: &Value) -> Result<Playlist, String> {
    // Entries are episode page links, so each one is extracted again with full metadata.
    let entries: Vec<PlaylistEntry> = show["episodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["premium"].as_bool() != Some(true))
        .filter_map(|e| {
            let ep = str_of(&e["episodeUrl"]).or_else(|| str_of(&e["id"]))?;
            Some(PlaylistEntry { kind: None,
                url: format!("https://shows.acast.com/{slug}/episodes/{ep}"),
                title: str_of(&e["title"]),
                thumbnail: str_of(&e["image"]),
                duration: e["duration"].as_u64(),
            })
        })
        .collect();
    if entries.is_empty() {
        return Err("This Acast show has no public episodes".into());
    }
    Ok(Playlist {
        id: str_of(&show["id"]).unwrap_or_else(|| slug.to_string()),
        title: str_of(&show["title"]).unwrap_or_else(|| slug.to_string()),
        extractor: NAME.into(),
        thumbnail: first_thumbnail(&entries),
        entries,
    })
}

fn api(http: &Http, path: &str) -> Result<Value, String> {
    let page = http.get(&format!("{FEEDER}/{path}"), &[("Accept", "application/json")])?;
    match page.status {
        404 => Err("Acast has no such show or episode".into()),
        s if s >= 400 => Err(format!("Acast answered HTTP {s}")),
        _ => serde_json::from_str(&page.body).map_err(|_| "Acast answered with something that is not JSON".to_string()),
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match parse_target(url).ok_or("Unsupported Acast link: expected an episode (shows.acast.com/<show>/episodes/<episode>) or a show (acast.com/<show>)")? {
        Target::Episode { show, episode } => {
            parse_episode(&api(http, &format!("{show}/episodes/{episode}?showInfo=true"))?).map(Extracted::Media)
        }
        Target::Show(show) => parse_show(&show, &api(http, &show)?).map(Extracted::Playlist),
    }
}

#[cfg(test)]
mod tests {
    use super::{matches, parse_episode, parse_show, parse_target, Target};
    use serde_json::json;

    fn ep(show: &str, episode: &str) -> Option<Target> {
        Some(Target::Episode { show: show.into(), episode: episode.into() })
    }

    #[test]
    fn hosts() {
        for h in ["acast.com", "www.acast.com", "shows.acast.com", "embed.acast.com", "play.acast.com"] {
            assert!(matches(h), "{h}");
        }
        for h in ["sphinx.acast.com", "open.acast.com", "feeder.acast.com", "acast.com.example.org"] {
            assert!(!matches(h), "{h}"); // audio and API hosts: generic
        }
    }

    #[test]
    fn targets() {
        assert_eq!(parse_target("https://shows.acast.com/sparpodcast/episodes/2.raggarmordet"), ep("sparpodcast", "2.raggarmordet"));
        assert_eq!(parse_target("https://www.acast.com/sparpodcast/2.raggarmordet"), ep("sparpodcast", "2.raggarmordet"));
        assert_eq!(parse_target("http://embed.acast.com/adambuxton/ep.12-xmas"), ep("adambuxton", "ep.12-xmas"));
        assert_eq!(parse_target("https://play.acast.com/s/sparpodcast/2a92b283-1a75"), ep("sparpodcast", "2a92b283-1a75"));
        assert_eq!(parse_target("https://www.acast.com/todayinfocus"), Some(Target::Show("todayinfocus".into())));
        assert_eq!(parse_target("https://shows.acast.com/sparpodcast"), Some(Target::Show("sparpodcast".into())));
        assert_eq!(parse_target("http://play.acast.com/s/ft-banking-weekly"), Some(Target::Show("ft-banking-weekly".into())));
        assert_eq!(parse_target("https://play.acast.com/"), None);
        assert_eq!(parse_target("https://shows.acast.com/a/b/c/d"), None);
    }

    #[test]
    fn episode() {
        let v = json!({
            "id": "2a92b283", "title": "2. Raggarmordet &amp; co", "duration": 2766, "premium": false,
            "url": "https://sphinx.acast.com/sparpodcast/ep/media.mp3", "image": "https://assets.pippa.io/x.jpg",
            "link": "https://play.acast.com/s/sparpodcast/ep", "show": {"title": "Spår", "author": "Third Ear Studio"}
        });
        let m = parse_episode(&v).unwrap();
        assert_eq!((m.title.as_str(), m.uploader.as_deref(), m.duration), ("2. Raggarmordet & co", Some("Spår"), Some(2766)));
        assert_eq!(m.formats[0].url, "https://sphinx.acast.com/sparpodcast/ep/media.mp3");
        assert_eq!(m.thumbnail.as_deref(), Some("https://assets.pippa.io/x.jpg"));
        assert!(parse_episode(&json!({"id": "x", "title": "t", "premium": true, "url": "https://a/b.mp3"})).is_err());
        assert!(parse_episode(&json!({"id": "x", "title": "t"})).is_err());
    }

    #[test]
    fn show() {
        let v = json!({"id": "d826", "title": "Spår", "episodes": [
            {"id": "a1", "episodeUrl": "ep-one", "title": "One"},
            {"id": "a2", "title": "Two"},
            {"id": "a3", "episodeUrl": "paid", "premium": true},
        ]});
        let p = parse_show("sparpodcast", &v).unwrap();
        assert_eq!((p.id.as_str(), p.title.as_str()), ("d826", "Spår"));
        let urls: Vec<&str> = p.entries.iter().map(|e| e.url.as_str()).collect();
        assert_eq!(urls, ["https://shows.acast.com/sparpodcast/episodes/ep-one", "https://shows.acast.com/sparpodcast/episodes/a2"]);
        assert!(parse_show("x", &json!({"episodes": []})).is_err());
    }
}
