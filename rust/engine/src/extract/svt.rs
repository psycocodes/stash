//! SVT Play videos (`svtplay.se/video/<id>`, `svtplay.se/klipp/<id>`): metadata and streams from SVT's public
//! video-player API. HLS masters are listed and the downloader picks the variant; DASH manifests are skipped
//! because the downloader cannot read them. When SVT flags a video as Sweden-only, one HLS master is read
//! first and the video fails with the geo message only if the CDN refuses it; no geo bypass is attempted. Livestreams, channel and series pages are not supported.
//!
//! Independent implementation; yt-dlp's `svt.py` (Unlicense) was read for the API endpoint and the reference
//! and subtitle fields. Verified live on 2026-12-15 with yt-dlp's test video `86dbVEq` (not geo-blocked): the
//! API answers 200 and its HLS master answers 200. No media body was downloaded.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use serde_json::Value;
use std::collections::HashSet;
use ytdlp_utils::determine_ext;

pub const NAME: &str = "svt";

pub fn matches(host: &str) -> bool {
    matches!(host, "svtplay.se" | "www.svtplay.se")
}

/// The video id from `/video/<id>/…` or `/klipp/<id>/…`.
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        ["video" | "klipp", id, ..] if id.chars().all(|c| c.is_ascii_alphanumeric()) => Some(id.to_string()),
        _ => None,
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported SVT link: expected a video page (svtplay.se/video/<id>)")?;
    let v = http
        .get_json(&format!("https://api.svt.se/videoplayer-api/video/{id}"), &[])
        .map_err(|e| format!("SVT says: {e}"))?;
    if v["live"].as_bool() == Some(true) {
        return Err("SVT livestreams are not supported yet".into());
    }
    // A geo flag is content metadata, so viewers in Sweden must still get the streams; the CDN decides.
    let geo = v.pointer("/rights/geoBlockedSweden").and_then(Value::as_bool) == Some(true);
    const GEO: &str = "This SVT video is only available in Sweden";

    let mut formats = Vec::new();
    let mut seen = HashSet::new();
    for r in v["videoReferences"].as_array().into_iter().flatten() {
        let Some(url) = r["url"].as_str().filter(|u| u.starts_with("https://")) else { continue };
        if determine_ext(url, "") != "m3u8" || !seen.insert(url) {
            continue;
        }
        let kind = r["playerType"].as_str().or(r["format"].as_str()).unwrap_or("hls");
        let mut f = hls_format(url);
        f.id = kind.to_string();
        // The full CMAF master carries every audio track; the other masters repeat parts of it.
        f.preferred = kind == "hls-cmaf-full";
        formats.push(f);
    }
    if formats.is_empty() {
        return Err(if geo { GEO.into() } else { "SVT has no playable streams for this video".into() });
    }
    if geo && !http.get(&formats[0].url, &[]).is_ok_and(|p| p.status < 400 && p.body.starts_with("#EXTM3U")) {
        return Err(GEO.into());
    }

    let subtitles = v["subtitleReferences"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let url = s["url"].as_str().filter(|u| determine_ext(u, "") == "vtt")?;
            let lang = s["language"].as_str().unwrap_or("sv");
            Some(Subtitle { lang: lang.into(), name: lang.into(), url: url.into(), ext: "vtt".into(), auto: false })
        })
        .collect();

    let title = v["episodeTitle"].as_str().or(v["programTitle"].as_str()).ok_or("SVT gave no title")?;
    Ok(Extracted::Media(Media {
        id,
        title: title.to_string(),
        uploader: None,
        duration: v["contentDuration"].as_u64().or(v["materialLength"].as_u64()),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: v.pointer("/thumbnailMap/url").and_then(Value::as_str).map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::video_id;

    #[test]
    fn ids() {
        assert_eq!(video_id("https://www.svtplay.se/video/86dbVEq/anders-hansen-moter-1/anders-tegnell").as_deref(), Some("86dbVEq"));
        assert_eq!(video_id("https://www.svtplay.se/klipp/KkAkXGY/trailer").as_deref(), Some("KkAkXGY"));
        assert_eq!(video_id("https://www.svtplay.se/kanaler/svt1"), None);
        assert_eq!(video_id("https://www.svtplay.se/rederiet?tab=season-2-jpmQYgn"), None);
    }
}
