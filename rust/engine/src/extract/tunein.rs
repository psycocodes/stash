//! TuneIn stations (`tunein.com/radio/<name>-s<id>/`), podcast episodes
//! (`tunein.com/podcasts/<show>-p<id>/?topicId=<id>`) and embed players (`tunein.com/embed/player/<guide id>`).
//! `opml.radiotime.com/Tune.ashx` lists the stream URLs for a guide id and `api.tunein.com/profiles/<id>`
//! gives the title and details. A station is a live stream, recorded until it is stopped (see
//! `download::sequential`); an episode is the published MP3/AAC file.
//!
//! Independent implementation; yt-dlp's `tunein.py` (Unlicense) was read for the two endpoints.
//! Verified live on 2026-12-16 (see `NAME`'s SITES line): the Jazz24 station and a podcast episode.
//! Stations that are geo-locked or subscription-only answer an empty or refused stream list here and
//! fail with that reason; podcast show pages are not expanded.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "tunein";

static STATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/radio/[^/?#]*?-?(s\d+)/?$").unwrap());
static EPISODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/podcasts(?:/[^/?#]+){1,2}/?$").unwrap());
static GUIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z]\d+$").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "tunein.com" | "www.tunein.com")
}

/// The guide id (`s34682` for a station, `t236404354` for an episode) a link names.
fn guide_id(url: &str) -> Result<String, String> {
    let u = url::Url::parse(url).map_err(|_| format!("Not a TuneIn link: {url}"))?;
    let path = u.path();
    if let Some(c) = STATION.captures(path) {
        return Ok(c[1].to_string());
    }
    if let Some(rest) = path.strip_prefix("/embed/player/") {
        let id = rest.trim_end_matches('/');
        if GUIDE.is_match(id) {
            return Ok(id.to_string());
        }
    }
    if EPISODE.is_match(path) {
        let topic = u.query_pairs().find(|(k, _)| k.eq_ignore_ascii_case("topicid")).map(|(_, v)| v.into_owned());
        if let Some(t) = topic.filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())) {
            return Ok(format!("t{t}"));
        }
        return Err("This TuneIn link is a podcast show; open one of its episodes (the link with ?topicId=...)".into());
    }
    Err("Unsupported TuneIn link: expected a station (tunein.com/radio/<name>-s<id>/), a podcast episode (tunein.com/podcasts/<show>-p<id>/?topicId=<id>) or an embed player".into())
}

/// Stream URLs from a `Tune.ashx` answer: HLS as an HLS format, `mp3`/`aac`/`ogg` as direct streams.
fn formats(tune: &Value) -> Vec<Format> {
    let mut out: Vec<Format> = Vec::new();
    for s in tune["body"].as_array().map(Vec::as_slice).unwrap_or_default() {
        let Some(url) = s["url"].as_str().filter(|u| u.starts_with("http")) else { continue };
        match s["media_type"].as_str() {
            Some("hls") => {
                if !out.iter().any(|f| f.id == "hls") {
                    out.push(hls_format(url));
                }
            }
            Some(ext @ ("mp3" | "aac" | "ogg")) => out.push(file_format(&format!("{ext}-{}", out.len()), url, ext)),
            _ => {} // flash and other players are not files
        }
    }
    out
}

fn media(id: &str, profile: &Value, tune: &Value, page: &str) -> Result<Media, String> {
    let item = &profile["Item"];
    let live = item["Actions"]["Play"]["IsLive"].as_bool().unwrap_or(false);
    if item["Actions"]["Play"]["SubscriptionRequired"].as_bool() == Some(true) {
        return Err("This TuneIn item needs a TuneIn subscription".into());
    }
    let formats = formats(tune);
    if formats.is_empty() {
        let status = tune["head"]["status"].as_str().unwrap_or("");
        return Err(if status.is_empty() || status == "200" {
            "TuneIn lists no stream for this item (it may be geo-locked or off air)".into()
        } else {
            format!("TuneIn refused the stream list (status {status}); the item may be geo-locked or unavailable")
        });
    }
    let location = item["Properties"]["Location"]["DisplayName"].as_str().filter(|_| live);
    Ok(Media {
        id: id.to_string(),
        title: item["Title"].as_str().unwrap_or("TuneIn").to_string(),
        uploader: location.map(str::to_string),
        // TuneIn's episode `Duration` is not reliable (a re-uploaded file ran 6% longer on 2026-12-16),
        // and a wrong figure fails the finished-file check, so none is claimed.
        duration: None,
        extractor: NAME.into(),
        webpage_url: page.to_string(),
        thumbnail: item["Image"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: id.starts_with('s'),
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = guide_id(url)?;
    let tune = http.get_json(&format!("https://opml.radiotime.com/Tune.ashx?formats=mp3,aac,ogg,hls&id={id}&render=json"), &[])?;
    let profile = http.get_json(&format!("https://api.tunein.com/profiles/{id}"), &[])?;
    if profile["Item"]["GuideId"].is_null() {
        return Err("This TuneIn page was not found".into());
    }
    Ok(Extracted::Media(media(&id, &profile, &tune, url)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn links() {
        assert!(matches("tunein.com"));
        assert_eq!(guide_id("https://tunein.com/radio/Jazz24-885-s34682/").unwrap(), "s34682");
        assert_eq!(guide_id("https://tunein.com/radio/s34682").unwrap(), "s34682");
        assert_eq!(guide_id("https://tunein.com/podcasts/Technology-Podcasts/Lex-Fridman-Podcast-p1153019/?topicId=236404354").unwrap(), "t236404354");
        assert_eq!(guide_id("https://tunein.com/podcasts/p1153019/?topicid=7").unwrap(), "t7");
        assert_eq!(guide_id("https://tunein.com/embed/player/s6404/").unwrap(), "s6404");
        assert!(guide_id("https://tunein.com/podcasts/Lex-Fridman-Podcast-p1153019/").unwrap_err().contains("show"));
        assert!(guide_id("https://tunein.com/").is_err());
        assert!(guide_id("https://tunein.com/embed/player/../x").is_err());
    }

    #[test]
    fn station() {
        let tune = json!({"head": {"status": "200"}, "body": [
            {"element": "audio", "url": "https://knkx-live-a.edge.audiocdn.com/6285_128k?source=TuneIn&gdpr=0", "bitrate": 128, "media_type": "mp3"},
            {"url": "https://example.com/live.m3u8", "media_type": "hls"},
            {"url": "https://example.com/x.swf", "media_type": "flash"}
        ]});
        let profile = json!({"Item": {"GuideId": "s34682", "Title": "Jazz24", "Image": "http://cdn/logo.jpg",
            "Properties": {"Location": {"DisplayName": "Seattle-Tacoma, US"}},
            "Actions": {"Play": {"IsLive": true, "SubscriptionRequired": false}}}});
        let m = media("s34682", &profile, &tune, "https://tunein.com/radio/Jazz24-885-s34682/").unwrap();
        assert_eq!(m.title, "Jazz24");
        assert_eq!(m.uploader.as_deref(), Some("Seattle-Tacoma, US"));
        assert_eq!(m.duration, None);
        assert_eq!(m.formats.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["mp3-0", "hls"]);
    }

    #[test]
    fn episode_and_failures() {
        let tune = json!({"head": {"status": "200"}, "body": [{"url": "https://media.example/ep.mp3", "media_type": "mp3"}]});
        let profile = json!({"Item": {"GuideId": "t1", "Title": "#351", "Actions": {"Play": {"IsLive": false, "Duration": 8330}}}});
        let m = media("t1", &profile, &tune, "x").unwrap();
        assert_eq!((m.duration, m.uploader), (None, None));

        let empty = json!({"head": {"status": "200"}, "body": []});
        assert!(media("t1", &profile, &empty, "x").unwrap_err().contains("no stream"));
        let refused = json!({"head": {"status": "403"}, "body": []});
        assert!(media("t1", &profile, &refused, "x").unwrap_err().contains("403"));
        let sub = json!({"Item": {"Title": "t", "Actions": {"Play": {"SubscriptionRequired": true}}}});
        assert!(media("t1", &sub, &tune, "x").unwrap_err().contains("subscription"));
    }
}
