//! PBS videos (`pbs.org/video/<id>`, `pbs.org/video/<slug>`, `player.pbs.org/…/partnerplayer/<id>`):
//! the player page's `window.videoBridge` (older pages: `PBS.videoData`) JSON lists the encodings; each is a redirect service
//! (`urs.pbs.org/redirect/<hash>/?format=json`) that answers the HLS playlist or an MP4 URL. HLS is
//! listed and the downloader picks the variant; MP4 is listed only when the video has no HLS.
//! Captions come from the `cc` map (WebVTT, else SRT). Videos PBS licenses for the United States
//! only answer the redirect service with HTTP 403 and fail with PBS's message; nothing is done to
//! change the apparent location. DRM-flagged videos fail.
//!
//! Independent implementation; yt-dlp's `pbs.py` (Unlicense) was read for the player page flow, the
//! redirect service and its error codes. Verified 2026-12-16 from India, logged out: probes of
//! `pbs.org/video/2365245528` and `/2365641075` (FRONTLINE, HLS plus MP4 encodings) and a full download of
//! `/2365297690` at 360p (5050 s, h264 + aac, English WebVTT, ffmpeg decode clean). Other videos'
//! player pages say "not available" from India.
//! Not covered: station-domain pages (`thirteen.org`, `pbssocal.org`, …), `pbskids.org`, and the
//! old `pbs.org/wgbh/…` article pages with tabbed or JS-built players. The 403 region answer of the
//! redirect service was not seen live: the free VPN plan has no US exit choice (RO only).

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::determine_ext;

pub const NAME: &str = "pbs";

static VIDEO_DATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)(?:PBS\.videoData\s*=\s*|window\.videoBridge\s*=\s*)(\{.+?\});\s*\n").unwrap());
/// Media ids on a `/video/<slug>` page, most specific first (all seen in yt-dlp's tests).
static PAGE_ID: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r#"\\"videoTPMediaId\\":\\"(\d+)\\""#,
        r#"class="coveplayerid">(\d+)<"#,
        r#"<div[^>]+\bdata-cove-id=["'](\d+)""#,
        r#"<iframe[^>]+\bsrc=["'](?:https?:)?//(?:video|player)\.pbs\.org/(?:widget/)?partnerplayer/(\d+)"#,
        r"\bhttps?://player\.pbs\.org/[\w-]+player/(\d+)",
    ]
    .iter()
    .map(|r| Regex::new(r).unwrap())
    .collect()
});

pub fn matches(host: &str) -> bool {
    matches!(host, "pbs.org" | "www.pbs.org" | "player.pbs.org" | "video.pbs.org")
}

/// The numeric media id of `/video/<id>` and `…player/<id>` links.
fn media_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let id = match segs.as_slice() {
        ["video", id] => id,
        ["widget", p, id] | [p, id] if p.ends_with("player") => id,
        _ => return None,
    };
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

/// The id a `/video/<slug>` page embeds.
fn page_media_id(html: &str) -> Option<String> {
    PAGE_ID.iter().find_map(|re| re.captures(html).map(|c| c[1].to_string()))
}

/// Redirect-service URLs of a player-data object: recommended and alternate encodings, then the list.
fn encoding_urls(data: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let named = ["recommended_encoding", "alternate_encoding"].into_iter().filter_map(|k| data[k]["url"].as_str());
    let listed = data["encodings"].as_array().into_iter().flatten().filter_map(Value::as_str);
    for u in named.chain(listed).filter(|u| u.starts_with("http")) {
        if !out.iter().any(|o| o == u) {
            out.push(u.to_string());
        }
    }
    out
}

/// "Program - Title" when the title is only an episode label ("Full Episode").
fn full_title(data: &Value, id: &str) -> String {
    let title = data["title"].as_str().unwrap_or("").trim();
    match data.pointer("/program/title").and_then(Value::as_str).map(str::trim).filter(|p| !p.is_empty()) {
        Some(p) if title.is_empty() => p.to_string(),
        Some(p) if title.starts_with(p) => title.to_string(),
        Some(p) => format!("{p} - {title}"),
        None if title.is_empty() => format!("PBS video {id}"),
        None => title.to_string(),
    }
}

fn subtitles(data: &Value) -> Vec<Subtitle> {
    let cc = &data["cc"];
    ["WebVTT", "SRT"]
        .iter()
        .find_map(|k| cc[*k].as_str().filter(|u| u.starts_with("http")).map(|u| (u, if *k == "SRT" { "srt" } else { "vtt" })))
        .map(|(u, ext)| Subtitle { lang: "en".into(), name: "en".into(), url: u.into(), ext: ext.into(), auto: false })
        .into_iter()
        .collect()
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = match media_id(url) {
        Some(id) => id,
        None => {
            let page = http.get(url, &[])?;
            if page.status >= 400 {
                return Err(format!("PBS answered HTTP {} for this page", page.status));
            }
            page_media_id(&page.body).ok_or("Unsupported PBS link: no video found on the page (station-domain and pbs.org/wgbh pages are not supported)")?
        }
    };

    // The widget and portal players can list different encodings; the first one with data gives the metadata.
    let mut data = Value::Null;
    let mut redirects: Vec<String> = Vec::new();
    for player in ["widget/partnerplayer", "portalplayer"] {
        let Ok(page) = http.get(&format!("https://player.pbs.org/{player}/{id}"), &[]) else { continue };
        let Some(d) = VIDEO_DATA.captures(&page.body).and_then(|c| serde_json::from_str::<Value>(&c[1]).ok()) else { continue };
        for u in encoding_urls(&d) {
            if !redirects.contains(&u) {
                redirects.push(u);
            }
        }
        if data.is_null() {
            data = d;
        }
    }
    if data.is_null() {
        return Err("PBS gave no player data for this video (it may be removed or not available outside the United States)".into());
    }
    if data["has_drm"].as_bool() == Some(true) {
        return Err("This PBS video is DRM-protected and cannot be downloaded".into());
    }

    let (mut hls, mut files) = (Vec::new(), Vec::new());
    for (i, r) in redirects.iter().enumerate() {
        let info = http.get_json(&format!("{r}?format=json"), &[]).map_err(|e| format!("PBS says: {e}"))?;
        if info["status"].as_str() == Some("error") {
            let code = info["http_code"].as_u64().unwrap_or(0);
            return Err(match code {
                101 => "PBS says: this video is not yet available".into(),
                403 => "PBS says: this video is not available in your region due to rights restrictions".into(),
                404 => "PBS says: the video cannot be played at the moment, try again later".into(),
                410 => "PBS says: this video has expired and is no longer available".into(),
                _ => format!("PBS says: {}", info["message"].as_str().unwrap_or("the video is unavailable")),
            });
        }
        let Some(u) = info["url"].as_str().filter(|u| u.starts_with("http")) else { continue };
        if determine_ext(u, "") == "m3u8" {
            hls.push(hls_format(u));
        } else {
            files.push(file_format(&format!("mp4-{i}"), u, "mp4"));
        }
    }
    let formats = if hls.is_empty() { files } else { hls.into_iter().take(1).collect() };
    if formats.is_empty() {
        return Err("PBS listed no playable streams for this video".into());
    }

    Ok(Extracted::Media(Media {
        title: full_title(&data, &id),
        id,
        uploader: data.pointer("/program/title").and_then(Value::as_str).map(str::to_string),
        duration: data["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: data["image_url"].as_str().map(str::to_string),
        formats,
        subtitles: subtitles(&data),
        filename: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `window.videoBridge` as served for pbs.org/video/2365245528 on 2026-12-16 (captions cut to two).
    const DATA: &str = r#"{"id":"2365245528","title":"United States of Secrets (Part One)","duration":6851,"has_drm":false,
        "encodings":["https://urs.pbs.org/redirect/aaa/","https://urs.pbs.org/redirect/bbb/"],
        "recommended_encoding":{"url":"https://urs.pbs.org/redirect/aaa/","eeid":"hls"},
        "program":{"title":"FRONTLINE"},"image_url":"https://image.pbs.org/x.jpg",
        "cc":{"SRT":"https://ga.pbs-video.pbs.org/c.srt","WebVTT":"https://ga.pbs-video.pbs.org/c.vtt"}}"#;

    #[test]
    fn ids() {
        assert_eq!(media_id("http://www.pbs.org/video/2365245528/").as_deref(), Some("2365245528"));
        assert_eq!(media_id("https://player.pbs.org/widget/partnerplayer/2365297708/?start=0").as_deref(), Some("2365297708"));
        assert_eq!(media_id("https://player.pbs.org/portalplayer/3004638221/?uid=").as_deref(), Some("3004638221"));
        assert_eq!(media_id("https://www.pbs.org/video/caregiving"), None);
        assert_eq!(media_id("https://www.pbs.org/wgbh/nova/earth/killer-typhoon.html"), None);
    }

    #[test]
    fn page_ids() {
        assert_eq!(page_media_id(r#"..{\"videoTPMediaId\":\"3004638221\",..."#).as_deref(), Some("3004638221"));
        assert_eq!(page_media_id(r#"<iframe width="1" src="//video.pbs.org/widget/partnerplayer/2365297708/">"#).as_deref(), Some("2365297708"));
        assert_eq!(page_media_id("<html>nothing</html>"), None);
    }

    #[test]
    fn data_to_fields() {
        let d: Value = serde_json::from_str(DATA).unwrap();
        assert_eq!(encoding_urls(&d), ["https://urs.pbs.org/redirect/aaa/", "https://urs.pbs.org/redirect/bbb/"]);
        assert_eq!(full_title(&d, "1"), "FRONTLINE - United States of Secrets (Part One)");
        let s = subtitles(&d);
        assert_eq!((s.len(), s[0].ext.as_str()), (1, "vtt"));
        for lead in ["PBS.videoData = ", "window.videoBridge = "] {
            let page = format!("x\n{lead}{DATA};\ny");
            assert!(VIDEO_DATA.captures(&page).is_some(), "{lead}");
        }
        let titled: Value = serde_json::json!({"title": "FRONTLINE: Gaza", "program": {"title": "FRONTLINE"}});
        assert_eq!(full_title(&titled, "1"), "FRONTLINE: Gaza");
    }
}
