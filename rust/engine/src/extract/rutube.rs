//! Rutube videos (`rutube.ru/video/<hash>/`, `/play/embed/<hash>`, `/live/video/<hash>/`): metadata
//! from `api/video/<hash>`, playable sources from `api/play/options/<hash>` (`video_balancer`
//! holds HLS playlists, captions are listed beside them). Private links (`/video/private/<hash>/?p=…`)
//! pass their share token on, as the site's player does; numeric embed ids (`/play/embed/<n>`) are
//! resolved through the options API's `effective_video`. Live streams are not supported.
//!
//! Independent implementation; yt-dlp's `rutube.py` (Unlicense) was read for the endpoints.
//! Verified live on 2026-12-15: both API answers for a public test video. The HLS host
//! (bl.rutube.ru) did not answer from that network, so no playlist was seen.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "rutube";

static VIDEO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:live/video|video/private|video|play/embed|embed)/([\da-z]{32}|\d+)(?:/|$)").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "rutube.ru" | "www.rutube.ru")
}

/// The id (a 32-character hash, or digits for an embed) and the private-link token query, if any.
fn video_id(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    let id = VIDEO.captures(u.path())?[1].to_string();
    let token = u.query_pairs().find(|(k, v)| k == "p" && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
    Some((id, token.map(|(_, v)| format!("&p={v}")).unwrap_or_default()))
}

/// Rutube's own message when a blocking rule (region or rights) applies to the video.
fn blocked(opts: &Value) -> Option<String> {
    (opts["detail"]["type"] == "blocking_rule").then(|| {
        let why = opts["detail"]["languages"].as_array().and_then(|l| l.iter().find_map(|x| x["title"].as_str()));
        format!("Rutube says: {}", why.unwrap_or("this video is blocked"))
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, token) = video_id(url).ok_or("Unsupported Rutube link: expected a video page (rutube.ru/video/<id>/)")?;
    let options = |id: &str| http.get_json(&format!("https://rutube.ru/api/play/options/{id}/?format=json&no_404=true{token}"), &[]);
    let (id, opts) = if id.bytes().all(|b| b.is_ascii_digit()) {
        let opts = options(&id)?;
        if let Some(why) = blocked(&opts) {
            return Err(why);
        }
        let real = opts["effective_video"].as_str().filter(|v| v.len() == 32 && v.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("Rutube gave no video for this embed")?.to_string();
        (real, Some(opts))
    } else {
        (id, None)
    };
    let info = http.get_json(&format!("https://rutube.ru/api/video/{id}/?format=json{token}"), &[])?;
    if info["is_livestream"].as_bool() == Some(true) {
        return Err("Rutube live streams are not supported".into());
    }
    let opts = match opts {
        Some(o) => o,
        None => options(&id)?,
    };
    if let Some(why) = blocked(&opts) {
        return Err(why);
    }
    // `default` and `m3u8` often name the same playlist; keep one entry per URL.
    let mut formats: Vec<Format> = Vec::new();
    for (name, src) in opts["video_balancer"].as_object().into_iter().flatten() {
        let Some(src) = src.as_str() else { continue };
        if formats.iter().any(|f| f.url == src) {
            continue;
        }
        formats.push(if ytdlp_utils::determine_ext(src, "") == "m3u8" { hls_format(src) } else { file_format(name, src, "mp4") });
    }
    if formats.is_empty() {
        return Err("Rutube gave no playable stream for this video".into());
    }
    let subtitles = opts["captions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            Some(Subtitle {
                lang: c["code"].as_str()?.into(),
                name: c["langTitle"].as_str().unwrap_or_default().into(),
                url: c["file"].as_str()?.into(),
                ext: "vtt".into(),
                auto: false,
            })
        })
        .collect();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: info["title"].as_str().unwrap_or(id.as_str()).to_string(),
        uploader: info.pointer("/author/name").and_then(Value::as_str).map(str::to_string),
        duration: info["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: format!("https://rutube.ru/video/{id}/"),
        thumbnail: info["thumbnail_url"].as_str().map(str::to_string),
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
        let h = "3eac3b4561676c17df9132a9a1e62e3e";
        let id = |u: &str| video_id(u).map(|(id, _)| id);
        assert_eq!(id(&format!("https://rutube.ru/video/{h}/?pl_id=4252")).as_deref(), Some(h));
        assert_eq!(id(&format!("https://rutube.ru/play/embed/{h}")).as_deref(), Some(h));
        assert_eq!(id(&format!("https://rutube.ru/live/video/{h}/")).as_deref(), Some(h));
        assert_eq!(video_id(&format!("https://rutube.ru/video/private/{h}/?p=Ab-9_x")), Some((h.into(), "&p=Ab-9_x".into())));
        assert_eq!(id("https://rutube.ru/play/embed/3568183").as_deref(), Some("3568183"));
        assert_eq!(id("https://rutube.ru/video/zzz/"), None);
    }
}
