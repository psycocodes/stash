//! hearthis.at tracks (`hearthis.at/<artist>/<track>/`, optional unlisted share secret
//! `/<artist>/<track>/<secret>/`, `/embed/`) and sets (`hearthis.at/<artist>/set/<slug>/`,
//! `hearthis.at/set/<id>/`).
//!
//! Metadata and audio links come from the public `api-v2.hearthis.at` JSON endpoint: tracks carry
//! `stream_url` (MP3) and, when the artist enables public downloads, `download_url` +
//! `download_filename` (often the original WAV or MP3, which is preferred over the MP3 stream).
//! Sets hit `api-v2.hearthis.at/<artist>/set/<slug>/` (a JSON array of tracks), using the page's
//! `oembed.json` when available for the display title. Private tracks without a share secret and
//! fan-exclusive tracks fail with a clear error.
//!
//! Independent implementation; yt-dlp's `hearthisat.py` (Unlicense) was read for the
//! `api-v2.hearthis.at` endpoint and track JSON fields. Verified live on 2026-12-15:
//! `api-v2.hearthis.at/moofi/dr-kreep/` and `api-v2.hearthis.at/djfenzy/f-e-e-l-i-n-g/` returned
//! 200 JSON (`stream_url` 301->301->206 `audio/mpeg` and `download_url` 301->302->206 `audio/x-wav`
//! on `bytes 0-1000`); `api-v2.hearthis.at/twitchsf/dj-jim-hopkins-totally-bitchin-80s-dance-mix/`
//! returned 200 JSON with `downloadable: "0"` and `stream_url`;
//! `api-v2.hearthis.at/tindalos/0001-tindalos-gnrique/` returned 403 `{"code":"private"}` while
//! `.../eQd/` returned 200 JSON; `api-v2.hearthis.at/moofi/set/modular-melodies/` returned a 6-track
//! JSON array and `hearthis.at/moofi/set/modular-melodies/oembed.json` returned the set title.
//! UNVERIFIED: a live `fan_exclusive_play` or `fan_exclusive_download` payload and a private set.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, first_thumbnail};
use serde_json::Value;

pub const NAME: &str = "hearthis";

const API: &str = "https://api-v2.hearthis.at";
const ACCEPT_JSON: &[(&str, &str)] = &[("Accept", "application/json")];

pub fn matches(host: &str) -> bool {
    matches!(host, "hearthis.at" | "www.hearthis.at")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Track {
        api_path: String,
        webpage_url: String,
    },
    Set {
        api_path: String,
        webpage_url: String,
        oembed_url: Option<String>,
        fallback_title: String,
    },
}

fn is_reserved_root(seg: &str) -> bool {
    matches!(
        seg,
        "categories"
            | "feed"
            | "search"
            | "discover"
            | "news"
            | "imprint"
            | "privacy"
            | "terms"
            | "contact"
            | "about"
            | "login"
            | "signup"
            | "register"
            | "settings"
            | "upload"
            | "radio"
            | "live"
            | "charts"
            | "pro"
            | "premium"
            | "podcasts"
            | "embed"
            | "api"
            | "playlist.php"
    )
}

fn is_track_subroute(seg: &str) -> bool {
    matches!(
        seg,
        "listen" | "download" | "oembed.json" | "oembed.xml" | "comments" | "likes" | "reposts" | "podcast"
    )
}

fn slug_title(slug: &str) -> String {
    let cleaned = slug.replace(['-', '_'], " ");
    let trimmed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if trimmed.is_empty() {
        slug.to_string()
    } else {
        trimmed
    }
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        ["set", id] | ["set", id, "embed"] if !id.is_empty() && !is_track_subroute(id) => {
            Some(Target::Set {
                api_path: format!("set/{id}/"),
                webpage_url: format!("https://hearthis.at/set/{id}/"),
                oembed_url: None,
                fallback_title: (*id).to_string(),
            })
        }
        [artist, "set", slug] | [artist, "set", slug, "embed"]
            if !is_reserved_root(artist) && *artist != "set" && !slug.is_empty() && !is_track_subroute(slug) =>
        {
            let webpage_url = format!("https://hearthis.at/{artist}/set/{slug}/");
            Some(Target::Set {
                api_path: format!("{artist}/set/{slug}/"),
                oembed_url: Some(format!("{webpage_url}oembed.json")),
                webpage_url,
                fallback_title: slug_title(slug),
            })
        }
        [artist, "set", slug, secret]
            if !is_reserved_root(artist)
                && *artist != "set"
                && !slug.is_empty()
                && !is_track_subroute(secret) =>
        {
            Some(Target::Set {
                api_path: format!("{artist}/set/{slug}/{secret}/"),
                webpage_url: format!("https://hearthis.at/{artist}/set/{slug}/{secret}/"),
                oembed_url: None,
                fallback_title: slug_title(slug),
            })
        }
        [artist, track]
            if !is_reserved_root(artist)
                && *artist != "set"
                && !matches!(*track, "set" | "sets")
                && !is_track_subroute(track) =>
        {
            Some(Target::Track {
                api_path: format!("{artist}/{track}/"),
                webpage_url: format!("https://hearthis.at/{artist}/{track}/"),
            })
        }
        [artist, track, "embed"]
            if !is_reserved_root(artist) && *artist != "set" && !matches!(*track, "set" | "sets") =>
        {
            Some(Target::Track {
                api_path: format!("{artist}/{track}/"),
                webpage_url: format!("https://hearthis.at/{artist}/{track}/"),
            })
        }
        [artist, track, secret]
            if !is_reserved_root(artist)
                && *artist != "set"
                && !matches!(*track, "set" | "sets")
                && !is_track_subroute(secret) =>
        {
            Some(Target::Track {
                api_path: format!("{artist}/{track}/{secret}/"),
                webpage_url: format!("https://hearthis.at/{artist}/{track}/{secret}/"),
            })
        }
        _ => None,
    }
}

fn non_empty_str(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn non_empty_url(v: &Value) -> Option<String> {
    non_empty_str(v).filter(|s| s.starts_with("http://") || s.starts_with("https://"))
}

fn json_flag(v: &Value) -> Option<bool> {
    match v {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => n.as_i64().map(|i| i != 0),
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" => Some(true),
            "0" | "false" | "no" | "" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn duration_secs(v: &Value) -> Option<u64> {
    v.as_u64()
        .or_else(|| v.as_f64().filter(|d| *d >= 0.0).map(|d| d.round() as u64))
        .or_else(|| {
            v.as_str()
                .and_then(|s| s.trim().parse::<f64>().ok())
                .filter(|d| *d >= 0.0)
                .map(|d| d.round() as u64)
        })
}

fn audio_ext(filename: Option<&str>, url: &str) -> Option<String> {
    for candidate in filename.into_iter().chain(std::iter::once(url)) {
        let ext = ytdlp_utils::determine_ext(candidate, "").to_ascii_lowercase();
        if matches!(
            ext.as_str(),
            "mp3" | "m4a" | "ogg" | "oga" | "opus" | "flac" | "wav" | "aac" | "weba" | "wma"
        ) {
            return Some(ext);
        }
    }
    None
}

fn parse_api_response(status: u16, body: &str, kind: &str) -> Result<Value, String> {
    let parsed = serde_json::from_str::<Value>(body);
    if let Ok(v) = &parsed {
        if v["status"].as_str() == Some("error") {
            let code = v["code"].as_str().unwrap_or("");
            let msg = v["message"].as_str().map(str::trim).unwrap_or("");
            if code == "private" || msg.to_ascii_lowercase().contains("private") {
                return Err(format!("This hearthis.at {kind} is private; only public {kind}s are supported"));
            }
            if status == 404 || status == 410 || code == "gone" {
                return Err(format!("hearthis.at says this {kind} was not found or has been removed"));
            }
            if !msg.is_empty() {
                return Err(format!("hearthis.at error: {msg}"));
            }
        }
    }
    match status {
        401 | 403 => Err(format!("This hearthis.at {kind} is private or requires permission; only public {kind}s are supported")),
        404 | 410 => Err(format!("hearthis.at says this {kind} was not found or has been removed")),
        s if s >= 400 => Err(format!("hearthis.at answered HTTP {s} for this {kind}")),
        _ => parsed.map_err(|e| format!("invalid JSON from hearthis.at: {e}")),
    }
}

fn api_get(http: &Http, api_path: &str, kind: &str) -> Result<Value, String> {
    let page = http.get(&format!("{API}/{api_path}"), ACCEPT_JSON)?;
    parse_api_response(page.status, &page.body, kind)
}

fn parse_track(v: &Value, default_webpage_url: &str) -> Result<Media, String> {
    if !v.is_object() {
        return Err("hearthis.at returned no track details".into());
    }
    if json_flag(&v["fan_exclusive_play"]) == Some(true) {
        return Err("This hearthis.at track is for fans only; only public tracks are supported".into());
    }

    let webpage_url = non_empty_url(&v["permalink_url"]).unwrap_or_else(|| default_webpage_url.to_string());
    let mut formats: Vec<Format> = Vec::new();

    if json_flag(&v["downloadable"]) != Some(false) && json_flag(&v["fan_exclusive_download"]) != Some(true) {
        if let Some(dl_url) = non_empty_url(&v["download_url"]) {
            // Guard against legacy tracks whose download_url points back to the track webpage.
            let points_to_page = dl_url.trim_end_matches('/') == webpage_url.trim_end_matches('/')
                || dl_url.trim_end_matches('/') == default_webpage_url.trim_end_matches('/');
            if !points_to_page {
                if let Some(ext) = audio_ext(v["download_filename"].as_str(), &dl_url) {
                    formats.push(file_format("download", &dl_url, &ext));
                }
            }
        }
    }

    if let Some(stream_url) = non_empty_url(&v["stream_url"]) {
        let mut fmt = file_format("stream", &stream_url, "mp3");
        // Select chooses the highest (preferred, https, bitrate); mark stream secondary when download exists.
        fmt.preferred = formats.is_empty();
        formats.push(fmt);
    }

    if formats.is_empty() {
        if json_flag(&v["private"]) == Some(true) {
            return Err("This hearthis.at track is private; only public tracks are supported".into());
        }
        return Err("This hearthis.at track has no public audio stream".into());
    }

    let id = non_empty_str(&v["id"])
        .or_else(|| v["id"].as_u64().map(|n| n.to_string()))
        .ok_or("hearthis.at returned a track without an id")?;
    let title = non_empty_str(&v["title"]).unwrap_or_else(|| format!("hearthis.at track {id}"));
    let uploader = non_empty_str(&v["user"]["username"]).or_else(|| non_empty_str(&v["user"]["permalink"]));
    let duration = duration_secs(&v["duration"]);
    let thumbnail = non_empty_url(&v["artwork_url"])
        .or_else(|| non_empty_url(&v["artwork_url_retina"]))
        .or_else(|| non_empty_url(&v["thumb_hires"]))
        .or_else(|| non_empty_url(&v["thumb"]));

    Ok(Media {
        id,
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url,
        thumbnail,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    })
}

fn set_id_from_oembed(html: &str) -> Option<String> {
    let rest = html.split("hearthis_at_set_").nth(1)?;
    let id = rest.split(['"', '\'', ' ']).next()?.trim();
    (!id.is_empty()).then(|| id.to_string())
}

fn parse_set(v: &Value, id: String, title: String) -> Result<Playlist, String> {
    let items = v.as_array().ok_or("hearthis.at returned an unexpected set response")?;
    if items.is_empty() {
        return Err("This hearthis.at set was not found or has no tracks".into());
    }
    let entries: Vec<PlaylistEntry> = items
        .iter()
        .filter_map(|item| {
            let url = non_empty_url(&item["permalink_url"]).or_else(|| {
                let artist = non_empty_str(&item["user"]["permalink"])?;
                let slug = non_empty_str(&item["permalink"])?;
                Some(format!("https://hearthis.at/{artist}/{slug}/"))
            })?;
            Some(PlaylistEntry { kind: None,
                url,
                title: non_empty_str(&item["title"]),
                thumbnail: non_empty_url(&item["artwork_url"]).or_else(|| non_empty_url(&item["thumb"])),
                duration: duration_secs(&item["duration"]),
            })
        })
        .collect();
    if entries.is_empty() {
        return Err("This hearthis.at set has no public tracks".into());
    }
    let thumbnail = first_thumbnail(&entries);
    Ok(Playlist { id, title, extractor: NAME.into(), entries, thumbnail })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let target = parse_target(url).ok_or(
        "Unsupported hearthis.at link: expected a track (hearthis.at/<artist>/<track>/) or a set (hearthis.at/<artist>/set/<slug>/)",
    )?;
    match target {
        Target::Track { api_path, webpage_url } => {
            let v = api_get(http, &api_path, "track")?;
            parse_track(&v, &webpage_url).map(Extracted::Media)
        }
        Target::Set { api_path, oembed_url, fallback_title, .. } => {
            let v = api_get(http, &api_path, "set")?;
            let oembed = oembed_url
                .and_then(|u| http.get(&u, ACCEPT_JSON).ok())
                .filter(|p| p.status < 400)
                .and_then(|p| serde_json::from_str::<Value>(&p.body).ok());
            let title = oembed
                .as_ref()
                .and_then(|o| non_empty_str(&o["title"]))
                .unwrap_or(fallback_title);
            let id = oembed
                .as_ref()
                .and_then(|o| o["html"].as_str())
                .and_then(set_id_from_oembed)
                .unwrap_or_else(|| api_path.trim_matches('/').to_string());
            parse_set(&v, id, title).map(Extracted::Playlist)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{matches, parse_api_response, parse_set, parse_target, parse_track, set_id_from_oembed, Target};
    use serde_json::json;

    #[test]
    fn hosts() {
        assert!(matches("hearthis.at"));
        assert!(matches("www.hearthis.at"));
        assert!(!matches("api-v2.hearthis.at"));
        assert!(!matches("hearthis.app"));
        assert!(!matches("hearthis.at.example.com"));
    }

    #[test]
    fn targets() {
        assert_eq!(
            parse_target("https://hearthis.at/moofi/dr-kreep/"),
            Some(Target::Track {
                api_path: "moofi/dr-kreep/".into(),
                webpage_url: "https://hearthis.at/moofi/dr-kreep/".into(),
            })
        );
        assert_eq!(
            parse_target("https://www.hearthis.at/moofi/dr-kreep?fbclid=1"),
            Some(Target::Track {
                api_path: "moofi/dr-kreep/".into(),
                webpage_url: "https://hearthis.at/moofi/dr-kreep/".into(),
            })
        );
        assert_eq!(
            parse_target("https://hearthis.at/moofi/dr-kreep/embed/"),
            Some(Target::Track {
                api_path: "moofi/dr-kreep/".into(),
                webpage_url: "https://hearthis.at/moofi/dr-kreep/".into(),
            })
        );
        assert_eq!(
            parse_target("https://hearthis.at/tindalos/0001-tindalos-gnrique/eQd/"),
            Some(Target::Track {
                api_path: "tindalos/0001-tindalos-gnrique/eQd/".into(),
                webpage_url: "https://hearthis.at/tindalos/0001-tindalos-gnrique/eQd/".into(),
            })
        );
        assert_eq!(
            parse_target("https://hearthis.at/moofi/set/modular-melodies/"),
            Some(Target::Set {
                api_path: "moofi/set/modular-melodies/".into(),
                webpage_url: "https://hearthis.at/moofi/set/modular-melodies/".into(),
                oembed_url: Some("https://hearthis.at/moofi/set/modular-melodies/oembed.json".into()),
                fallback_title: "modular melodies".into(),
            })
        );
        assert_eq!(
            parse_target("https://hearthis.at/set/10416-34080/"),
            Some(Target::Set {
                api_path: "set/10416-34080/".into(),
                webpage_url: "https://hearthis.at/set/10416-34080/".into(),
                oembed_url: None,
                fallback_title: "10416-34080".into(),
            })
        );
        assert_eq!(parse_target("https://hearthis.at/"), None);
        assert_eq!(parse_target("https://hearthis.at/moofi/"), None);
        assert_eq!(parse_target("https://hearthis.at/categories/ambient/"), None);
        assert_eq!(parse_target("https://hearthis.at/moofi/set/"), None);
        assert_eq!(parse_target("https://hearthis.at/moofi/dr-kreep/listen/"), None);
        assert_eq!(parse_target("https://hearthis.at/moofi/dr-kreep/download/"), None);
    }

    #[test]
    fn track_with_download_and_stream() {
        let v = json!({
            "id": "150939",
            "private": "0",
            "duration": "70",
            "downloadable": "1",
            "fan_exclusive_play": 0,
            "fan_exclusive_download": 0,
            "title": "Dr. Kreep",
            "permalink_url": "https://hearthis.at/moofi/dr-kreep/",
            "artwork_url": "https://img.hearthis.at/art.jpg",
            "user": { "username": "Moofi", "permalink": "moofi" },
            "stream_url": "https://hearthis.app/moofi/dr-kreep/listen/?s=uUA",
            "download_url": "https://hearthis.app/moofi/dr-kreep/download/?secret=Oc6sA",
            "download_filename": "Dr. Kreep.wav"
        });
        let m = parse_track(&v, "https://hearthis.at/moofi/dr-kreep/").unwrap();
        assert_eq!(m.id, "150939");
        assert_eq!(m.title, "Dr. Kreep");
        assert_eq!(m.uploader.as_deref(), Some("Moofi"));
        assert_eq!(m.duration, Some(70));
        assert_eq!(m.thumbnail.as_deref(), Some("https://img.hearthis.at/art.jpg"));
        assert_eq!(m.formats.len(), 2);
        assert_eq!((m.formats[0].id.as_str(), m.formats[0].ext.as_str(), m.formats[0].preferred), ("download", "wav", true));
        assert_eq!((m.formats[1].id.as_str(), m.formats[1].ext.as_str(), m.formats[1].preferred), ("stream", "mp3", false));
    }

    #[test]
    fn track_stream_only_and_errors() {
        let v = json!({
            "id": "811296",
            "duration": "4360",
            "downloadable": "0",
            "download_url": "",
            "download_filename": "mix.mp3",
            "title": "Totally Bitchin' 80's Dance Mix!",
            "user": { "username": "TwitchSF" },
            "stream_url": "https://hearthis.app/twitchsf/mix/listen/?s=7SZ"
        });
        let m = parse_track(&v, "https://hearthis.at/twitchsf/mix/").unwrap();
        assert_eq!(m.formats.len(), 1);
        assert_eq!((m.formats[0].id.as_str(), m.formats[0].ext.as_str(), m.formats[0].preferred), ("stream", "mp3", true));

        let fan_dl = json!({
            "id": "1",
            "downloadable": "1",
            "fan_exclusive_download": 1,
            "download_url": "https://hearthis.app/a/b/download/",
            "download_filename": "b.wav",
            "stream_url": "https://hearthis.app/a/b/listen/"
        });
        let m2 = parse_track(&fan_dl, "https://hearthis.at/a/b/").unwrap();
        assert_eq!(m2.formats.len(), 1);
        assert_eq!(m2.formats[0].id, "stream");

        let gated = json!({ "id": "2", "fan_exclusive_play": 1, "stream_url": "https://hearthis.app/a/b/listen/" });
        assert!(parse_track(&gated, "https://hearthis.at/a/b/").unwrap_err().contains("fans only"));

        let priv_err = parse_api_response(403, r#"{"status":"error","message":"Private Sound","code":"private"}"#, "track").unwrap_err();
        assert!(priv_err.contains("private"));
        let gone_err = parse_api_response(410, r#"{"status":"error","message":"Content Gone","code":"gone"}"#, "track").unwrap_err();
        assert!(gone_err.contains("not found"));
    }

    #[test]
    fn sets() {
        let arr = json!([
            { "id": "1237019", "title": "bloon two", "permalink_url": "https://hearthis.at/moofi/bloon-two/" },
            { "id": "1236851", "title": "bloon one", "permalink": "bloon-one", "user": { "permalink": "moofi" } }
        ]);
        let p = parse_set(&arr, "10416-34080".into(), "Modular Melodies".into()).unwrap();
        assert_eq!(p.id, "10416-34080");
        assert_eq!(p.title, "Modular Melodies");
        assert_eq!(p.entries.len(), 2);
        assert_eq!(p.entries[0].url, "https://hearthis.at/moofi/bloon-two/");
        assert_eq!(p.entries[1].url, "https://hearthis.at/moofi/bloon-one/");
        assert_eq!(
            set_id_from_oembed(r#"<iframe id="hearthis_at_set_10416-34080" src="https://hearthis.at/set/10416-34080/embed/"></iframe>"#).as_deref(),
            Some("10416-34080")
        );
    }
}
