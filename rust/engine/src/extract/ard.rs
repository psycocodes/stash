//! ARD Mediathek videos (`ardmediathek.de/video/<slug>/…/<id>`, `/player/<id>`, `/<channel>/video/…`):
//! metadata and streams from the page-gateway JSON the website renders. Progressive MP4 files and HLS
//! masters are listed; the downloader picks the variant. When the API marks an item geo-blocked, one HLS
//! master is read first, and the item fails with the geo message only if the CDN refuses it. Livestreams,
//! login-only and age-restricted items are not supported.
//!
//! Independent implementation; yt-dlp's `ard.py` (Unlicense) was read for the page-gateway endpoint,
//! the content-id rule and the stream and subtitle fields. Verified live on 2026-12-15: the page gateway
//! answers 200 for yt-dlp's tagesschau test item (not geo-blocked), and its HLS master answers 200 with
//! seven variants. No media body was downloaded.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Protocol, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "ard";

static RESOLUTION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"_(\d+)x(\d+)\.mp4$").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "ardmediathek.de" | "www.ardmediathek.de" | "beta.ardmediathek.de")
}

/// The item id: the last path segment of a `video/`, `player/` or `live/` page.
fn item_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let kind = segs.iter().rposition(|s| matches!(*s, "video" | "player" | "live"))?;
    let id = *segs.last()?;
    (segs.len() > kind + 1 && id.chars().all(|c| c.is_ascii_alphanumeric())).then(|| id.to_string())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = item_id(url).ok_or("Unsupported ARD link: expected a video page (ardmediathek.de/video/…)")?;
    let page = http
        .get_json(&format!("https://api.ardmediathek.de/page-gateway/pages/ard/item/{id}?embedded=false&mcV6=true"), &[])
        .map_err(|e| format!("ARD says: {e}"))?;
    let player = page["widgets"]
        .as_array()
        .and_then(|w| w.iter().find(|w| matches!(w["type"].as_str(), Some("player_ondemand" | "player_live"))))
        .ok_or("This ARD page has no playable video")?;
    if player["type"] == "player_live" {
        return Err("ARD livestreams are not supported yet".into());
    }
    if player["blockedByFsk"] == true {
        return Err("This ARD video is only for age-verified viewers or after 22:00".into());
    }
    if player["blockedByLoginOnly"] == true {
        return Err("This ARD video needs a login, which is not supported".into());
    }
    let media = &player["mediaCollection"]["embedded"];
    // A geo flag is content metadata, so viewers in Germany must still get the streams; the CDN decides.
    let geo = player["geoblocked"] == true || media["isGeoBlocked"] == true;

    let files = media["streams"].as_array().into_iter().flatten().flat_map(|s| s["media"].as_array().into_iter().flatten());
    let mut formats = Vec::new();
    for (n, m) in files.enumerate() {
        let Some(url) = m["url"].as_str().filter(|u| u.starts_with("https://")) else { continue };
        let lang = m.pointer("/audios/0/languageCode").and_then(Value::as_str).unwrap_or("deu");
        // shortcut: secondary versions are recognised by their file name, upgrade when ARD's audio kind can be used
        let preferred = !url.contains("audiodeskription") && !url.contains("klaresprache");
        let mut f = if ytdlp_utils::determine_ext(url, "mp4") == "m3u8" {
            let mut f = hls_format(url);
            f.id = format!("hls-{n}");
            f
        } else {
            let mut f = file_format(&format!("http-{n}"), url, "mp4");
            f.height = RESOLUTION.captures(url).and_then(|c| c[2].parse().ok());
            f
        };
        f.language = Some(lang.to_string());
        f.preferred = preferred;
        formats.push(f);
    }
    const GEO: &str = "This ARD video is only available in Germany";
    if formats.is_empty() {
        return Err(if geo { GEO.into() } else { "ARD has no playable streams for this video".into() });
    }
    // With a geo flag, read one HLS master (a small manifest): refuse only when the CDN refuses it.
    if geo {
        let hls = formats.iter().find(|f| f.protocol == Protocol::Hls).ok_or(GEO)?;
        if !http.get(&hls.url, &[]).is_ok_and(|p| p.status < 400 && p.body.starts_with("#EXTM3U")) {
            return Err(GEO.into());
        }
    }

    let subtitles = media["subtitles"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let lang = s["languageCode"].as_str().unwrap_or("deu");
            let url = s["sources"].as_array()?.iter().find(|src| src["kind"] == "webvtt")?["url"].as_str()?;
            Some(Subtitle { lang: lang.into(), name: lang.into(), url: url.into(), ext: "vtt".into(), auto: false })
        })
        .collect();

    let meta = &media["meta"];
    let title = meta["title"].as_str().ok_or("ARD gave no title")?;
    // ARD's own numeric id is the one users know; the long crid is the fallback.
    let video_id = page.pointer("/tracking/atiCustomVars/contentId").and_then(Value::as_u64).map_or_else(|| id.clone(), |n| n.to_string());
    Ok(Extracted::Media(Media {
        id: video_id,
        title: title.to_string(),
        uploader: meta.pointer("/publicationService/name").and_then(Value::as_str).map(str::to_string),
        duration: meta["durationSeconds"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: meta["images"][0]["url"].as_str().map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::item_id;

    #[test]
    fn ids() {
        assert_eq!(
            item_id("https://www.ardmediathek.de/video/tagesschau-oder-tagesschau-20-00-uhr/das-erste/Y3JpZDovL2Rhc2Vyc3RlLmRlL3RhZ2Vzc2NoYXUvZmM4ZDUxMjgtOTE0ZC00Y2MzLTgzNzAtNDZkNGNiZWJkOTll").as_deref(),
            Some("Y3JpZDovL2Rhc2Vyc3RlLmRlL3RhZ2Vzc2NoYXUvZmM4ZDUxMjgtOTE0ZC00Y2MzLTgzNzAtNDZkNGNiZWJkOTll")
        );
        assert_eq!(item_id("https://www.ardmediathek.de/ard/player/Y3JpZDovL3N3ci5kZS9hZXgvbzEwNzE5MTU/").as_deref(), Some("Y3JpZDovL3N3ci5kZS9hZXgvbzEwNzE5MTU"));
        assert_eq!(item_id("https://www.ardmediathek.de/serie/quiz/staffel-1-originalversion/Y3JpZDovL3dkci5kZS9vbmUvcXVpeg/1/OV"), None);
    }
}
