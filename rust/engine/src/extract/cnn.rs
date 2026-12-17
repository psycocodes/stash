//! CNN video pages and articles with videos (`cnn.com/<yyyy>/<mm>/<dd>/.../video/<slug>`, any
//! article path on `cnn.com`, `edition.cnn.com`, `money.cnn.com`, `cnnespanol.cnn.com`).
//!
//! Each video is a `<div data-component-name="video-player" data-media-id=... >` in the page, with
//! headline, duration and poster as attributes. CNN's public `fave.api.cnn.io/v1/video` answers with
//! the progressive MP4 renditions (`files`) and WebVTT captions; the page's own public app id
//! (`window.env.TOP_AUTH_SERVICE_APP_ID`) opens `medium.ngtv.io/v2/media/<id>/desktop`, which names
//! the unencrypted HLS master. A page with several distinct videos is a playlist whose entries are
//! `<page>#<media id>`.
//!
//! Independent implementation; yt-dlp's `cnn.py` (Unlicense) was read for these endpoints.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::{clean_html, determine_ext, parse_duration, unescape_html};

pub const NAME: &str = "cnn";

static PLAYER_DIV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<div\b[^>]*\bdata-component-name\s*=\s*"video-player"[^>]*>"#).unwrap());
static ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)\b(data-[a-z-]+)\s*=\s*"([^"]*)""#).unwrap());
static APP_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""TOP_AUTH_SERVICE_APP_ID"\s*:\s*"([^"]+)""#).unwrap());
static FILE_RES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-(\d+)x(\d+)_(\d+)k\.mp4").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "cnn.com" | "www.cnn.com" | "edition.cnn.com" | "money.cnn.com" | "cnnespanol.cnn.com")
}

/// Pages with something to look at: not the site root and not `/audio/...`.
fn is_page(url: &str) -> bool {
    let Ok(u) = url::Url::parse(url) else { return false };
    let mut segs = u.path_segments().into_iter().flatten().filter(|s| !s.is_empty());
    segs.next().is_some_and(|first| !first.eq_ignore_ascii_case("audio"))
}

/// One `video-player` element of the page.
#[derive(Debug, PartialEq)]
struct Player {
    media_id: String,
    parent_uri: Option<String>,
    title: Option<String>,
    duration: Option<u64>,
    poster: Option<String>,
}

fn players(html: &str) -> Vec<Player> {
    let mut out: Vec<Player> = Vec::new();
    for tag in PLAYER_DIV.find_iter(html) {
        let attr = |name: &str| {
            ATTR.captures_iter(tag.as_str()).find(|c| &c[1] == name).map(|c| unescape_html(&c[2])).filter(|v| !v.trim().is_empty())
        };
        let Some(media_id) = attr("data-media-id") else { continue };
        if out.iter().any(|p| p.media_id == media_id) {
            continue;
        }
        // The poster attribute is a JSON object: {"big": {"uri": ...}, ...}.
        let poster = attr("data-poster-image-override")
            .and_then(|j| serde_json::from_str::<Value>(&j).ok())
            .and_then(|v| v.pointer("/big/uri").and_then(Value::as_str).map(str::to_string))
            .filter(|u| u.starts_with("https://"));
        out.push(Player {
            media_id,
            parent_uri: attr("data-video-resource-parent-uri"),
            title: attr("data-headline").map(|t| clean_html(&t)).filter(|t| !t.is_empty()),
            duration: attr("data-duration").and_then(|d| parse_duration(&d)).filter(|&d| d > 0.0).map(|d| d.round() as u64),
            poster,
        });
    }
    out
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    // Depth 2 below: plain media discovery only, so a page whose embed points back here cannot loop.
    if !is_page(url) {
        return super::generic::extract(http, url, opts, 2);
    }
    let (page_url, wanted) = match url.split_once('#') {
        Some((p, f)) => (p, Some(f)),
        None => (url, None),
    };
    let page = http.get(page_url, &[])?;
    if page.status >= 400 {
        return Err(format!("CNN returned HTTP {} for this link", page.status));
    }
    let mut list = players(&page.body);
    if list.is_empty() {
        return super::generic::extract(http, page_url, opts, 2).map_err(|_| "This CNN page has no video".to_string());
    }
    if let Some(id) = wanted {
        list.retain(|p| p.media_id == id);
    }
    let app_id = APP_ID.captures(&page.body).map(|c| c[1].to_string());
    if list.len() == 1 {
        return media(http, &list[0], app_id.as_deref(), page_url);
    }
    let id = page_url.split('/').rfind(|s| !s.is_empty()).unwrap_or("cnn").to_string();
    let entries = list.iter().map(|p| PlaylistEntry { kind: None, url: format!("{page_url}#{}", p.media_id), title: p.title.clone(), thumbnail: None, duration: None }).collect();
    Ok(Extracted::Playlist(Playlist { id: id.clone(), title: id, extractor: NAME.into(), entries, thumbnail: None }))
}

fn media(http: &Http, p: &Player, app_id: Option<&str>, page_url: &str) -> Result<Extracted, String> {
    let mut formats = Vec::new();
    let mut subtitles = Vec::new();
    if let Some(parent) = &p.parent_uri {
        let api = format!("https://fave.api.cnn.io/v1/video?id={}&stellarUri={parent}", p.media_id);
        // Best effort: the HLS master below may still work when this endpoint refuses.
        if let Ok(v) = http.get_json(&api, &[]) {
            let (f, s) = from_fave(&v);
            formats = f;
            subtitles = s;
        }
    }
    if let Some(app) = app_id {
        let api = format!("https://medium.ngtv.io/v2/media/{}/desktop?appId={app}", p.media_id);
        if let Some(m3u8) = http.get_json(&api, &[]).ok().as_ref().and_then(hls_url) {
            formats.push(hls_format(&m3u8));
        }
    }
    if formats.is_empty() {
        return Err("CNN gave no playable stream for this video".into());
    }
    Ok(Extracted::Media(Media {
        id: p.media_id.clone(),
        title: p.title.clone().unwrap_or_else(|| p.media_id.clone()),
        uploader: None,
        duration: p.duration,
        extractor: NAME.into(),
        webpage_url: page_url.into(),
        thumbnail: p.poster.clone(),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

/// MP4 renditions (`files[].fileUri`) and WebVTT captions of a fave API answer.
fn from_fave(v: &Value) -> (Vec<Format>, Vec<Subtitle>) {
    let formats = v["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f["fileUri"].as_str().filter(|u| u.starts_with("https://")))
        .enumerate()
        .map(|(i, u)| {
            let mut f = file_format(&format!("mp4-{i}"), u, "mp4");
            if let Some(c) = FILE_RES.captures(u) {
                f.height = c[2].parse().ok();
                f.bitrate = c[3].parse::<u64>().ok().map(|k| k * 1000);
            }
            f
        })
        .collect();
    let subtitles = v
        .pointer("/closedCaptions/types")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let t = &t["track"];
            let url = t["url"].as_str().filter(|u| u.starts_with("https://"))?;
            let lang = t["lang"].as_str().filter(|l| !l.is_empty()).unwrap_or("en").to_string();
            let name = t["label"].as_str().filter(|l| !l.is_empty()).unwrap_or(&lang).to_string();
            Some(Subtitle { lang, name, url: url.into(), ext: determine_ext(url, "vtt"), auto: false })
        })
        .collect();
    (formats, subtitles)
}

fn hls_url(v: &Value) -> Option<String> {
    v.pointer("/media/desktop/unprotected/unencrypted/url").and_then(Value::as_str).filter(|u| u.starts_with("https://")).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const PAGE: &str = r#"<div data-uri="x" data-component-name="video-player" data-media-id="med0e97" data-headline="Sancho &amp; Wembley"
        data-duration="06:13" data-video-resource-parent-uri="cms.cnn.com/_components/video-resource/instances/abc@published"
        data-poster-image-override="{&quot;big&quot;: { &quot;uri&quot;: &quot;https://media.cnn.com/p.jpg?c&#x3D;16x9&quot; }}"></div>
        <div data-component-name="video-player" data-media-id="med0e97" data-headline="dup"></div>
        <div data-component-name="video-player" data-media-id="me2f2d5" data-headline="Second"></div>
        <div data-component-name="video-resource" data-media-id="notaplayer"></div>
        <script>window.env={"A":1,"TOP_AUTH_SERVICE_APP_ID":"tok.en-1","B":2}</script>"#;

    #[test]
    fn hosts_and_pages() {
        assert!(matches("edition.cnn.com") && matches("cnn.com") && !matches("cnn.example.com"));
        assert!(is_page("https://edition.cnn.com/2024/05/31/sport/video/x"));
        assert!(!is_page("https://www.cnn.com/"));
        assert!(!is_page("https://www.cnn.com/audio/episodes/abc"));
    }

    #[test]
    fn finds_players_once_each() {
        let p = players(PAGE);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].media_id, "med0e97");
        assert_eq!(p[0].title.as_deref(), Some("Sancho & Wembley"));
        assert_eq!(p[0].duration, Some(373));
        assert_eq!(p[0].poster.as_deref(), Some("https://media.cnn.com/p.jpg?c=16x9"));
        assert_eq!(p[0].parent_uri.as_deref(), Some("cms.cnn.com/_components/video-resource/instances/abc@published"));
        assert_eq!(p[1].media_id, "me2f2d5");
        assert_eq!(APP_ID.captures(PAGE).unwrap()[1].to_string(), "tok.en-1");
    }

    #[test]
    fn fave_files_and_captions() {
        let v = json!({
            "files": [{"fileUri": "https://vod.example/cnn/v2/clips/a/mp4/x-1553374-1920x1080_8000k.mp4"}, {"fileUri": "http://insecure/x.mp4"}],
            "closedCaptions": {"types": [{"format": "webvtt", "track": {"lang": "en", "label": "English", "url": "https://vod.example/cc/x-cc.vtt"}}]}
        });
        let (f, s) = from_fave(&v);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].height, f[0].bitrate), (Some(1080), Some(8_000_000)));
        assert_eq!((s[0].lang.as_str(), s[0].ext.as_str(), s[0].name.as_str()), ("en", "vtt", "English"));
    }

    #[test]
    fn ngtv_hls() {
        let v = json!({"media": {"desktop": {"unprotected": {"unencrypted": {"url": "https://vod.example/cmaf/master_cl_de.m3u8"}}}}});
        assert_eq!(hls_url(&v).as_deref(), Some("https://vod.example/cmaf/master_cl_de.m3u8"));
        assert_eq!(hls_url(&json!({"media": {}})), None);
    }
}
