//! Mixlr live events (`<channel>.mixlr.com/events/<id>`) and recordings
//! (`<channel>.mixlr.com/recordings/<id>`). The public API at `api.mixlr.com/v3` gives a live event's
//! progressive stream (recorded until the broadcast ends or it is stopped, see `download::sequential`)
//! and a public recording's file (a signed storage link, valid for days). Events that are over, not
//! started yet, or not public have no stream and fail with that reason.
//!
//! Independent implementation; yt-dlp's `mixlr.py` (Unlicense) was read for the endpoints and fields.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "mixlr";

const API: &str = "https://api.mixlr.com/v3/channels";

static CHANNEL_HOST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:www\.)?[a-z0-9_-]+\.mixlr\.com$").unwrap());

pub fn matches(host: &str) -> bool {
    CHANNEL_HOST.is_match(host) && !matches!(host, "www.mixlr.com" | "api.mixlr.com")
}

#[derive(Debug, PartialEq)]
enum Kind {
    Event,
    Recording,
}

/// `(channel, kind, id)` from `<channel>.mixlr.com/events/<id>` or `/recordings/<id>`.
fn parse(url: &str) -> Result<(String, Kind, String), String> {
    let bad = || "Unsupported Mixlr link: expected <channel>.mixlr.com/events/<id> or <channel>.mixlr.com/recordings/<id>".to_string();
    let u = url::Url::parse(url).map_err(|_| bad())?;
    let host = u.host_str().ok_or_else(bad)?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let channel = host.strip_suffix(".mixlr.com").ok_or_else(bad)?.to_string();
    let segs: Vec<&str> = u.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect()).unwrap_or_default();
    match segs.as_slice() {
        [kind @ ("events" | "recordings"), id] if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => {
            Ok((channel, if *kind == "events" { Kind::Event } else { Kind::Recording }, id.to_string()))
        }
        _ => Err(bad()),
    }
}

fn s(v: &Value) -> Option<String> {
    v.as_str().filter(|x| !x.is_empty()).map(str::to_string)
}

/// A live stream's file type from its content type; radio servers often send nothing useful, so MP3.
fn stream_ext(content_type: &str) -> &'static str {
    match content_type.split(';').next().unwrap_or("").trim() {
        "audio/aac" | "audio/aacp" | "audio/x-aac" => "aac",
        "audio/ogg" | "application/ogg" => "ogg",
        _ => "mp3",
    }
}

/// A recording's record: its signed `url`.
fn recording(r: &Value, channel: &str, id: &str, page: &str) -> Result<Media, String> {
    let a = &r["data"]["attributes"];
    if a["access_level"].as_str().is_some_and(|l| l != "public") {
        return Err("This Mixlr recording is not public".into());
    }
    let url = s(&a["url"]).ok_or("This Mixlr recording has no audio file")?;
    let ext = match s(&a["file_format"]).as_deref() {
        Some(e @ ("mp3" | "m4a" | "aac" | "ogg" | "wav" | "flac")) => e.to_string(),
        _ => "mp3".to_string(),
    };
    Ok(Media {
        id: id.to_string(),
        title: s(&a["title"]).unwrap_or_else(|| format!("Mixlr recording {id}")),
        uploader: Some(channel.to_string()),
        duration: a["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: page.to_string(),
        thumbnail: s(&a["artwork_url"]),
        formats: vec![file_format(&ext, &url, &ext)],
        subtitles: vec![],
        filename: None, live: false,
    })
}

/// The stream URL of an event record, or the reason it has none.
fn event_stream(r: &Value) -> Result<String, String> {
    let a = &r["data"]["attributes"];
    if a["access_level"].as_str().is_some_and(|l| l != "public") {
        return Err("This Mixlr event is not public".into());
    }
    if let Some(url) = s(&r["included"][0]["attributes"]["progressive_stream_url"]) {
        return Ok(url);
    }
    Err(match (s(&a["ended_at"]), s(&a["starts_at"])) {
        (Some(_), _) => "This Mixlr event is over and has no stream".into(),
        (None, Some(start)) => format!("This Mixlr event has not started; it starts at {start}"),
        _ => "This Mixlr event has no stream".into(),
    })
}

fn event(r: &Value, stream: &str, content_type: &str, channel: &str, id: &str, page: &str) -> Media {
    let a = &r["data"]["attributes"];
    let ext = stream_ext(content_type);
    Media {
        id: id.to_string(),
        title: s(&a["title"]).unwrap_or_else(|| format!("Mixlr event {id}")),
        uploader: Some(channel.to_string()),
        duration: None,
        extractor: NAME.into(),
        webpage_url: page.to_string(),
        thumbnail: s(&a["artwork_url"]),
        formats: vec![file_format(ext, stream, ext)],
        subtitles: vec![],
        filename: None, live: false,
    }
}

fn api(http: &Http, path: &str) -> Result<Value, String> {
    let page = http.get(&format!("{API}/{path}"), &[])?;
    match page.status {
        404 => Err("Mixlr says this event or recording does not exist, or it is not public".into()),
        s if s >= 400 => Err(format!("Mixlr answered HTTP {s}")),
        _ => serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from Mixlr: {e}")),
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (channel, kind, id) = parse(url)?;
    Ok(Extracted::Media(match kind {
        Kind::Recording => recording(&api(http, &format!("{channel}/recordings/{id}"))?, &channel, &id, url)?,
        Kind::Event => {
            let r = api(http, &format!("{channel}/events/{id}"))?;
            let stream = event_stream(&r)?;
            // Open the stream once to learn its type; the body is not read.
            let open = http.open(&stream, &[], None)?;
            if open.status >= 400 {
                return Err(format!("This Mixlr stream is not available (HTTP {})", open.status));
            }
            event(&r, &stream, &open.content_type, &channel, &id, url)
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn links() {
        assert!(matches("suncity-104-9fm.mixlr.com") && matches("www.brcountdown.mixlr.com") && !matches("www.mixlr.com") && !matches("mixlr.com"));
        assert_eq!(parse("https://suncity-104-9fm.mixlr.com/events/4387115").unwrap(), ("suncity-104-9fm".into(), Kind::Event, "4387115".into()));
        assert_eq!(parse("https://www.brcountdown.mixlr.com/events/4395480").unwrap(), ("brcountdown".into(), Kind::Event, "4395480".into()));
        assert_eq!(parse("https://biblewayng.mixlr.com/recordings/2375193").unwrap().1, Kind::Recording);
        assert!(parse("https://sfr.mixlr.com/recordings").is_err());
        assert!(parse("https://sfr.mixlr.com/events/abc").is_err());
    }

    #[test]
    fn recordings() {
        let r = json!({"data": {"attributes": {"access_level": "public", "duration": 7187, "file_format": "mp3", "title": "S+V 47",
            "url": "https://storage.example/a/base.mp3?sig=1", "artwork_url": "https://img/x"}}});
        let m = recording(&r, "sfr", "3282727", "p").unwrap();
        assert_eq!((m.title.as_str(), m.duration, m.formats[0].ext.as_str(), m.uploader.as_deref()), ("S+V 47", Some(7187), "mp3", Some("sfr")));
        let private = json!({"data": {"attributes": {"access_level": "private", "url": "https://x"}}});
        assert!(recording(&private, "c", "1", "p").unwrap_err().contains("not public"));
        assert!(recording(&json!({"data": {"attributes": {}}}), "c", "1", "p").is_err());
    }

    #[test]
    fn events() {
        let live = json!({"data": {"attributes": {"title": "Live audio", "access_level": "public", "starts_at": "2026-12-03T21:14:44Z", "ended_at": null}},
            "included": [{"attributes": {"live": true, "progressive_stream_url": "https://listen.mixlr.com/abc"}}]});
        assert_eq!(event_stream(&live).unwrap(), "https://listen.mixlr.com/abc");
        let m = event(&live, "https://listen.mixlr.com/abc", "audio/aacp", "c", "5", "p");
        assert_eq!((m.title.as_str(), m.formats[0].ext.as_str()), ("Live audio", "aac"));
        assert_eq!(stream_ext("application/octet-stream"), "mp3");

        let over = json!({"data": {"attributes": {"access_level": "public", "ended_at": "2025-07-16T15:45:03Z"}}, "included": [{"attributes": {}}]});
        assert!(event_stream(&over).unwrap_err().contains("over"));
        let future = json!({"data": {"attributes": {"access_level": "public", "starts_at": "2027-01-01T00:00:00Z", "ended_at": null}}, "included": []});
        assert!(event_stream(&future).unwrap_err().contains("starts at 2027"));
    }
}
