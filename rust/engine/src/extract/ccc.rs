//! media.ccc.de conference talks (`media.ccc.de/v/<slug>`) and conference playlists
//! (`media.ccc.de/c/<conf>`) via the public `media.ccc.de/public/` JSON API.
//!
//! Talk pages expose their numeric `data-id` in HTML; `/public/events/<id>` returns all
//! progressive recordings (H.264 MP4, WebM, audio-only MP3/Opus) and SRT/VTT subtitle tracks.
//! Note that media.ccc.de's API sometimes lists video dimensions on audio-only MP3 entries, so
//! audio formats explicitly clear `height` and `vcodec`.
//!
//! Independent implementation; yt-dlp's `ccc.py` (Unlicense) was read for the URL shapes,
//! `data-id` pattern and `/public/events` / `/public/conferences` API endpoints.

use super::{encode_path, file_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::{determine_ext, mimetype2ext};

pub const NAME: &str = "ccc";

static EVENT_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"data-id=['"](\d+)['"]"#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "media.ccc.de" | "www.media.ccc.de")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Event(String),
    Conference(String),
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let mut segs = u.path_segments()?.filter(|s| !s.is_empty());
    let kind = segs.next()?;
    let id = segs.next()?.to_string();
    match kind {
        "v" => Some(Target::Event(id)),
        "c" => Some(Target::Conference(id)),
        _ => None,
    }
}

fn parse_event(event_id: &str, url: &str, data: &Value) -> Result<Media, String> {
    let title = data["title"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("media.ccc.de returned no title for this event")?
        .to_string();
    let orig_lang = data["original_language"].as_str().filter(|s| !s.is_empty());

    let mut formats: Vec<Format> = Vec::new();
    let mut subtitles: Vec<Subtitle> = Vec::new();

    for (idx, r) in data["recordings"].as_array().into_iter().flatten().enumerate() {
        let Some(rec_url) = r["recording_url"].as_str().filter(|u| u.starts_with("http")) else {
            continue;
        };
        let mime = r["mime_type"].as_str().unwrap_or("");
        let folder = r["folder"].as_str().unwrap_or("");
        let mut ext = determine_ext(rec_url, "");
        if ext.is_empty() && !mime.is_empty() {
            ext = mimetype2ext(mime);
        }
        let lang = r["language"].as_str().filter(|s| !s.is_empty());

        if mime == "application/x-subrip" || mime == "text/vtt" || matches!(ext.as_str(), "srt" | "vtt") {
            let sub_lang = lang.unwrap_or("und").to_string();
            let sub_ext = if ext.is_empty() { "srt".into() } else { ext };
            subtitles.push(Subtitle {
                lang: sub_lang.clone(),
                name: sub_lang,
                url: rec_url.to_string(),
                ext: sub_ext,
                auto: false,
            });
            continue;
        }

        if ext.is_empty() {
            continue;
        }
        let audio_only = mime.starts_with("audio/")
            || matches!(folder, "mp3" | "opus" | "ogg" | "flac" | "m4a")
            || matches!(ext.as_str(), "mp3" | "opus" | "ogg" | "flac" | "m4a");
        let id = match (lang, folder) {
            (Some(l), f) if !f.is_empty() => format!("{l}-{f}"),
            (Some(l), _) => l.to_string(),
            (None, f) if !f.is_empty() => f.to_string(),
            _ => format!("rec-{idx}"),
        };
        let mut f = file_format(&id, rec_url, &ext);
        if audio_only {
            f.vcodec = None;
            f.acodec = Some(ext);
            f.height = None;
        } else {
            f.height = r["height"].as_u64().map(|h| h as u32).filter(|&h| h > 0);
            if folder.contains("h264") || rec_url.contains("h264") {
                f.vcodec = Some("avc1".into());
                f.acodec = Some("mp4a".into());
            }
        }
        // CCC's `size` is rounded to whole MiB, whereas `download::parallel` treats `filesize` as exact bytes;
        // leaving it `None` lets the downloader read the exact `Content-Range` total from the CDN.
        f.language = lang.map(str::to_string);
        f.preferred = orig_lang.is_none_or(|o| lang == Some(o));
        formats.push(f);
    }

    if formats.is_empty() {
        return Err(format!("media.ccc.de has no playable recordings for event {event_id}"));
    }

    let uploader = data["persons"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|p| p.as_str().map(str::trim).filter(|s| !s.is_empty()))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|s| !s.is_empty());

    Ok(Media {
        id: event_id.to_string(),
        title,
        uploader,
        duration: data["length"].as_u64().filter(|&d| d > 0),
        extractor: NAME.into(),
        webpage_url: data["frontend_link"]
            .as_str()
            .filter(|u| u.starts_with("http"))
            .unwrap_or(url)
            .to_string(),
        thumbnail: data["thumb_url"].as_str().filter(|u| u.starts_with("http")).map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    })
}

fn parse_conference(conf_id: &str, data: &Value) -> Result<Playlist, String> {
    let title = data["title"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(conf_id)
        .to_string();
    let entries: Vec<PlaylistEntry> = data["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let url = e["frontend_link"].as_str().filter(|u| u.starts_with("http"))?.to_string();
            let title = e["title"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
            Some(PlaylistEntry { kind: None, url, title, thumbnail: None, duration: None })
        })
        .collect();
    if entries.is_empty() {
        return Err(format!("media.ccc.de conference {conf_id} has no events"));
    }
    Ok(Playlist {
        id: conf_id.to_string(),
        title,
        extractor: NAME.into(),
        entries,
        thumbnail: None,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match target(url).ok_or("Unsupported media.ccc.de link: expected media.ccc.de/v/<talk> or /c/<conference>")? {
        Target::Event(slug) => {
            let page = http.get(&format!("https://media.ccc.de/v/{}", encode_path(&slug)), &[])?;
            if page.status >= 400 {
                return Err(format!("media.ccc.de answered HTTP {} for this talk", page.status));
            }
            let event_id = EVENT_ID
                .captures(&page.body)
                .map(|c| c[1].to_string())
                .ok_or("media.ccc.de talk page had no event data-id")?;
            let data = http
                .get_json(&format!("https://media.ccc.de/public/events/{event_id}"), &[])
                .map_err(|e| format!("media.ccc.de API error: {e}"))?;
            Ok(Extracted::Media(parse_event(&event_id, url, &data)?))
        }
        Target::Conference(conf_id) => {
            let data = http
                .get_json(&format!("https://media.ccc.de/public/conferences/{}", encode_path(&conf_id)), &[])
                .map_err(|e| format!("media.ccc.de conference API error: {e}"))?;
            Ok(Extracted::Playlist(parse_conference(&conf_id, &data)?))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_targets() {
        assert_eq!(
            target("https://media.ccc.de/v/30C3_-_5443_-_en_-_saal_g_-_201312281830_-_introduction_to_processor_design_-_byterazor#video"),
            Some(Target::Event("30C3_-_5443_-_en_-_saal_g_-_201312281830_-_introduction_to_processor_design_-_byterazor".into()))
        );
        assert_eq!(target("https://www.media.ccc.de/c/DS2023"), Some(Target::Conference("DS2023".into())));
        assert_eq!(target("https://media.ccc.de/about.html"), None);
    }

    #[test]
    fn parses_event_fixture() {
        let json: Value = serde_json::from_str(
            r#"{
                "title": "Introduction to Processor Design",
                "length": 3710,
                "original_language": "eng",
                "persons": ["byterazor"],
                "thumb_url": "https://static.media.ccc.de/media/congress/2013/5443-h264-hq_preview.jpg",
                "frontend_link": "https://media.ccc.de/v/30C3-5443",
                "recordings": [
                    {"folder": "mp3", "mime_type": "audio/mpeg", "width": 640, "height": 360, "size": 28, "language": "eng", "recording_url": "https://cdn.media.ccc.de/talk.mp3"},
                    {"folder": "mp4", "mime_type": "video/mp4", "width": 640, "height": 360, "size": 224, "language": "eng", "recording_url": "https://cdn.media.ccc.de/talk_h264-hq.mp4"},
                    {"folder": "", "mime_type": "application/x-subrip", "language": "eng", "recording_url": "https://cdn.media.ccc.de/talk.srt"}
                ]
            }"#,
        )
        .unwrap();
        let m = parse_event("1839", "https://media.ccc.de/v/30C3-5443", &json).unwrap();
        assert_eq!(m.title, "Introduction to Processor Design");
        assert_eq!(m.uploader.as_deref(), Some("byterazor"));
        assert_eq!(m.duration, Some(3710));
        assert_eq!(m.formats.len(), 2);
        assert_eq!(m.formats[0].vcodec, None);
        assert_eq!(m.formats[0].height, None);
        assert_eq!(m.formats[0].filesize, None);
        assert_eq!(m.formats[1].vcodec.as_deref(), Some("avc1"));
        assert_eq!(m.formats[1].height, Some(360));
        assert_eq!(m.subtitles.len(), 1);
        assert_eq!(m.subtitles[0].ext, "srt");
    }

    #[test]
    fn parses_conference_fixture() {
        let json: Value = serde_json::from_str(
            r#"{"title": "Datenspuren 2023", "events": [{"title": "Talk 1", "frontend_link": "https://media.ccc.de/v/ds23-1"}]}"#,
        )
        .unwrap();
        let p = parse_conference("DS2023", &json).unwrap();
        assert_eq!(p.title, "Datenspuren 2023");
        assert_eq!(p.entries.len(), 1);
        assert_eq!(p.entries[0].url, "https://media.ccc.de/v/ds23-1");
    }
}
