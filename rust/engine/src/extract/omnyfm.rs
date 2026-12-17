//! Omny.fm podcast episodes (`omny.fm/shows/<show>/<episode>[/embed]`), playlists
//! (`omny.fm/shows/<show>/playlists/<playlist>[/embed]`) and shows (`omny.fm/shows/<show>`).
//!
//! Episode metadata and MP3 URLs come from the page's `__NEXT_DATA__` (`props.pageProps.clip`).
//! Shows and playlists expand to episode links via `api.omny.fm`. CDN hosts (`traffic.omny.fm`,
//! `omnycontent.com`) are not claimed, so direct audio links keep going to generic.
//!
//! Independent implementation; yt-dlp's `omnyfm.py` (Unlicense) was read for `__NEXT_DATA__`
//! paths and API endpoints.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use regex::Regex;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::LazyLock;
use ytdlp_utils::{clean_html, determine_ext};

pub const NAME: &str = "omnyfm";

const API: &str = "https://api.omny.fm";
const PAGE_SIZE: usize = 100;
const MAX_PAGES: usize = 200;

static NEXT_DATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<script[^>]*id=["']__NEXT_DATA__["'][^>]*>(.*?)</script>"#).expect("valid regex"));

pub fn matches(host: &str) -> bool {
    matches!(host, "omny.fm" | "www.omny.fm")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Episode { show: String, slug: String },
    Playlist { show: String, slug: String },
    Show(String),
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let mut segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if segs.last() == Some(&"embed") {
        segs.pop();
    }
    match segs.as_slice() {
        ["shows", show] if !show.is_empty() => Some(Target::Show((*show).to_string())),
        ["shows", show, "playlists", slug] if !show.is_empty() && !slug.is_empty() => {
            Some(Target::Playlist { show: (*show).to_string(), slug: (*slug).to_string() })
        }
        ["shows", show, slug] if !show.is_empty() && !slug.is_empty() && *slug != "playlists" => {
            Some(Target::Episode { show: (*show).to_string(), slug: (*slug).to_string() })
        }
        _ => None,
    }
}

fn str_of(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn page_props(html: &str) -> Option<Value> {
    let cap = NEXT_DATA.captures(html)?;
    let root: Value = serde_json::from_str(&cap[1]).ok()?;
    Some(root["props"]["pageProps"].clone())
}

fn parse_episode(clip: &Value, show: &str, slug: &str) -> Result<Media, String> {
    let audio = str_of(&clip["AudioUrl"])
        .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
        .ok_or("This Omny.fm episode has no public audio")?;
    let ext = determine_ext(&audio, "mp3").to_ascii_lowercase();
    let id = str_of(&clip["Slug"]).unwrap_or_else(|| slug.to_string());
    let title = str_of(&clip["Title"]).map(|t| clean_html(&t)).unwrap_or_else(|| id.clone());
    let duration = clip["DurationSeconds"]
        .as_u64()
        .or_else(|| clip["DurationSeconds"].as_f64().filter(|d| *d >= 0.0).map(|d| d.round() as u64));
    Ok(Media {
        id,
        title,
        uploader: str_of(&clip["Program"]["Name"]).map(|t| clean_html(&t)),
        duration,
        extractor: NAME.into(),
        webpage_url: str_of(&clip["PublishedUrl"]).unwrap_or_else(|| format!("https://omny.fm/shows/{show}/{slug}")),
        thumbnail: str_of(&clip["ImageUrl"]),
        formats: vec![file_format("audio", &audio, &ext)],
        subtitles: vec![],
        filename: None, live: false,
    })
}

fn append_clips(page: &Value, show: &str, entries: &mut Vec<PlaylistEntry>, seen: &mut HashSet<String>) -> usize {
    let mut added = 0;
    for clip in page["Clips"].as_array().into_iter().flatten() {
        let Some(slug) = str_of(&clip["Slug"]) else { continue };
        let url = format!("https://omny.fm/shows/{show}/{slug}");
        if seen.insert(url.clone()) {
            entries.push(PlaylistEntry { kind: None, url, title: str_of(&clip["Title"]).map(|t| clean_html(&t)), thumbnail: None, duration: None });
            added += 1;
        }
    }
    added
}

fn get_page(http: &Http, url: &str) -> Result<String, String> {
    let page = http.get(url, &[("Accept", "text/html")])?;
    match page.status {
        404 => Err("Omny.fm has no such show, playlist or episode".into()),
        s if s >= 400 => Err(format!("Omny.fm answered HTTP {s}")),
        _ => Ok(page.body),
    }
}

fn get_json(http: &Http, url: &str) -> Result<Value, String> {
    let page = http.get(url, &[("Accept", "application/json")])?;
    match page.status {
        404 => Err("Omny.fm API returned 404".into()),
        s if s >= 400 => Err(format!("Omny.fm API answered HTTP {s}")),
        _ => serde_json::from_str(&page.body).map_err(|_| "Omny.fm API answered with invalid JSON".to_string()),
    }
}

fn extract_show(http: &Http, show: &str, props: &Value) -> Result<Playlist, String> {
    let program = &props["program"];
    let org_id = str_of(&program["OrganizationId"]).ok_or("Omny.fm gave no organization id for this show")?;
    let prog_id = str_of(&program["Id"]).ok_or("Omny.fm gave no program id for this show")?;
    let title = str_of(&program["Name"]).map(|t| clean_html(&t)).unwrap_or_else(|| show.to_string());

    let mut entries = Vec::new();
    let mut seen_urls = HashSet::new();
    let mut seen_cursors = HashSet::new();
    let mut cursor: Option<String> = None;

    for _ in 0..MAX_PAGES {
        let url = match &cursor {
            Some(c) => format!("{API}/orgs/{org_id}/programs/{prog_id}/clips?pageSize={PAGE_SIZE}&cursor={c}"),
            None => format!("{API}/orgs/{org_id}/programs/{prog_id}/clips?pageSize={PAGE_SIZE}"),
        };
        let data = get_json(http, &url)?;
        if append_clips(&data, show, &mut entries, &mut seen_urls) == 0 {
            break;
        }
        let next = data["Cursor"]
            .as_u64()
            .map(|n| n.to_string())
            .or_else(|| str_of(&data["Cursor"]));
        match next {
            Some(c) if seen_cursors.insert(c.clone()) => cursor = Some(c),
            _ => break,
        }
    }

    if entries.is_empty() {
        return Err("This Omny.fm show has no public episodes".into());
    }
    Ok(Playlist { id: show.to_string(), title, extractor: NAME.into(), entries, thumbnail: None })
}

fn extract_playlist(http: &Http, show: &str, slug: &str, props: &Value) -> Result<Playlist, String> {
    let pl = &props["playlist"];
    let title = str_of(&pl["Title"]).map(|t| clean_html(&t)).unwrap_or_else(|| slug.to_string());

    let mut entries = Vec::new();
    let mut seen_urls = HashSet::new();
    let mut seen_ids = HashSet::new();
    let mut after_id: Option<String> = None;

    for _ in 0..MAX_PAGES {
        let url = match &after_id {
            Some(id) => format!("{API}/programs/{show}/playlists/{slug}/clips?direction=AfterExclusive&pageSize={PAGE_SIZE}&clipId={id}"),
            None => format!("{API}/programs/{show}/playlists/{slug}/clips?direction=AfterExclusive&pageSize={PAGE_SIZE}"),
        };
        let data = get_json(http, &url)?;
        if append_clips(&data, show, &mut entries, &mut seen_urls) == 0 {
            break;
        }
        if data["NextClipsAvailable"].as_bool() != Some(true) {
            break;
        }
        let last_id = data["Clips"].as_array().and_then(|a| a.last()).and_then(|c| str_of(&c["Id"]));
        match last_id {
            Some(id) if seen_ids.insert(id.clone()) => after_id = Some(id),
            _ => break,
        }
    }

    if entries.is_empty() {
        return Err("This Omny.fm playlist has no public episodes".into());
    }
    Ok(Playlist { id: slug.to_string(), title, extractor: NAME.into(), entries, thumbnail: None })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let target = parse_target(url).ok_or(
        "Unsupported Omny.fm link: expected an episode (omny.fm/shows/<show>/<episode>), playlist (omny.fm/shows/<show>/playlists/<slug>) or show (omny.fm/shows/<show>)",
    )?;
    let html = get_page(http, url)?;
    let props = page_props(&html).ok_or("Omny.fm page has no __NEXT_DATA__ metadata")?;
    match target {
        Target::Episode { show, slug } => {
            if props["clip"].is_null() {
                return Err("Omny.fm episode page has no clip metadata".into());
            }
            parse_episode(&props["clip"], &show, &slug).map(Extracted::Media)
        }
        Target::Show(show) => extract_show(http, &show, &props).map(Extracted::Playlist),
        Target::Playlist { show, slug } => extract_playlist(http, &show, &slug, &props).map(Extracted::Playlist),
    }
}

#[cfg(test)]
mod tests {
    use super::{append_clips, matches, page_props, parse_episode, parse_target, Target};
    use serde_json::json;
    use std::collections::HashSet;

    #[test]
    fn hosts() {
        assert!(matches("omny.fm") && matches("www.omny.fm"));
        assert!(!matches("traffic.omny.fm"));
        assert!(!matches("api.omny.fm"));
        assert!(!matches("omny.fm.example.org"));
    }

    #[test]
    fn targets() {
        assert_eq!(
            parse_target("https://omny.fm/shows/sleep-hub/cannabinoids-and-sleep"),
            Some(Target::Episode { show: "sleep-hub".into(), slug: "cannabinoids-and-sleep".into() })
        );
        assert_eq!(
            parse_target("https://www.omny.fm/shows/the-origin-of-things/a-song-of-hope/embed?t=10"),
            Some(Target::Episode { show: "the-origin-of-things".into(), slug: "a-song-of-hope".into() })
        );
        assert_eq!(
            parse_target("https://omny.fm/shows/sleep-hub/playlists/sleep-talk"),
            Some(Target::Playlist { show: "sleep-hub".into(), slug: "sleep-talk".into() })
        );
        assert_eq!(
            parse_target("https://omny.fm/shows/the-origin-of-things"),
            Some(Target::Show("the-origin-of-things".into()))
        );
        assert_eq!(parse_target("https://omny.fm/shows/bayfm-program03/playlists"), None);
        assert_eq!(parse_target("https://omny.fm/"), None);
    }

    #[test]
    fn episode_from_next_data() {
        let html = r#"<html><script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"clip":{
            "Slug":"cannabinoids-and-sleep",
            "Title":"Cannabinoids &amp; Sleep",
            "DurationSeconds":1840.274,
            "AudioUrl":"https://traffic.omny.fm/d/clips/1/2/3/audio.mp3",
            "ImageUrl":"https://www.omnycontent.com/img.jpg",
            "PublishedUrl":"https://omny.fm/shows/sleep-hub/cannabinoids-and-sleep",
            "Program":{"Name":"Sleep Talk"}
        }}}}</script></html>"#;
        let props = page_props(html).unwrap();
        let m = parse_episode(&props["clip"], "sleep-hub", "cannabinoids-and-sleep").unwrap();
        assert_eq!((m.id.as_str(), m.title.as_str(), m.uploader.as_deref(), m.duration), ("cannabinoids-and-sleep", "Cannabinoids & Sleep", Some("Sleep Talk"), Some(1840)));
        assert_eq!(m.formats[0].url, "https://traffic.omny.fm/d/clips/1/2/3/audio.mp3");
        assert_eq!(m.formats[0].ext, "mp3");
        assert!(parse_episode(&json!({"Title": "No audio"}), "s", "e").is_err());
    }

    #[test]
    fn clips_list() {
        let data = json!({"Clips": [
            {"Slug": "ep-1", "Title": "One"},
            {"Slug": "ep-1", "Title": "Dup"},
            {"Slug": "ep-2", "Title": "Two &amp; Half"}
        ]});
        let mut entries = Vec::new();
        let mut seen = HashSet::new();
        assert_eq!(append_clips(&data, "sleep-hub", &mut entries, &mut seen), 2);
        assert_eq!(entries[0].url, "https://omny.fm/shows/sleep-hub/ep-1");
        assert_eq!(entries[1].title.as_deref(), Some("Two & Half"));
    }
}
