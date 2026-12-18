//! MLB video clips (`mlb.com/video/<slug>`, `mlb.com/<team>/video/<slug>`, legacy
//! `mlb.com/.../video/<slug>/c-<id>`, and `m.mlb.com/shared/video/embed/embed.html?content_id=<id>`).
//!
//! Slug URLs query the public `fastball-gateway.mlb.com/graphql` `mediaPlayback` field, returning
//! title, duration, progressive MP4, adaptive HLS master, and WebVTT captions. Legacy numeric
//! `c-<id>` / `content_id=` URLs use `content.mlb.com/mlb/item/id/v1/<id>/details/web-v1.json`.
//! MLB.TV game streams (`/tv/...`) require an account and are refused; other MLB pages fall back
//! to generic discovery.
//!
//! Independent implementation; yt-dlp's `mlb.py` (Unlicense) was read for the URL shapes, the
//! GraphQL `mediaPlayback` query, and the `content.mlb.com` endpoint.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::{clean_html, determine_ext, parse_duration};

pub const NAME: &str = "mlb";

const GRAPHQL_API: &str = "https://fastball-gateway.mlb.com/graphql";
const CONTENT_API: &str = "https://content.mlb.com/mlb/item/id/v1";

static NAME_DIMS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"_(\d+)K_(\d+)X(\d+)").unwrap());
static URL_DIMS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"_(\d+)x(\d+)_(\d+)_(\d+)K\.mp4").unwrap());

pub fn matches(host: &str) -> bool {
    host == "mlb.com" || host.ends_with(".mlb.com")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Slug(String),
    LegacyId(String),
    Tv,
}

fn digits(s: &str) -> Option<&str> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then_some(s)
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if matches!(segs.first().copied(), Some("tv")) {
        return Some(Target::Tv);
    }
    if let Some(id) = u
        .query_pairs()
        .find(|(k, _)| k == "content_id")
        .and_then(|(_, v)| digits(&v).map(str::to_string))
    {
        return Some(Target::LegacyId(id));
    }
    match segs.as_slice() {
        ["video", _slug, c] | [_, "video", _slug, c] if c.starts_with("c-") => {
            digits(&c[2..]).map(|id| Target::LegacyId(id.to_string()))
        }
        ["video", slug] | [_, "video", slug]
            if valid_slug(slug) && !matches!(*slug, "topic" | "videocore") =>
        {
            Some(Target::Slug((*slug).to_string()))
        }
        _ => None,
    }
}

fn graphql_url(slug: &str) -> String {
    let query = format!(
        "{{ mediaPlayback(ids: \"{slug}\") {{ id title timestamp feeds(types: CMS) {{ duration closedCaptions image {{ cuts {{ width height src }} }} playbacks {{ name url }} }} }} }}"
    );
    let mut u = url::Url::parse(GRAPHQL_API).expect("valid GraphQL URL");
    u.query_pairs_mut().append_pair("query", &query);
    u.into()
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    match parse_target(url) {
        Some(Target::Tv) => Err("MLB.TV streams require an MLB account, which this app does not support".into()),
        Some(Target::LegacyId(id)) => extract_legacy(http, &id, url),
        Some(Target::Slug(slug)) => {
            let page = http.get(&graphql_url(&slug), &[])?;
            if page.status >= 400 {
                return Err(format!("MLB returned HTTP {} for this video", page.status));
            }
            let json: Value = serde_json::from_str(&page.body)
                .map_err(|e| format!("MLB sent an unreadable video description: {e}"))?;
            if let Some(video) = json.pointer("/data/mediaPlayback/0").filter(|v| v.is_object())
                && let Some(feed) = video["feeds"].as_array().and_then(|f| f.first())
            {
                return from_feed(video, feed, &slug, url);
            }
            if let Some((_, id)) = slug.rsplit_once("-c")
                && let Some(id) = digits(id)
            {
                return extract_legacy(http, id, url);
            }
            Err("MLB has no video with this link".into())
        }
        None => {
            // Depth 2: plain media discovery only, so a page whose embed points back here cannot loop.
            super::generic::extract(http, url, opts, 2)
        }
    }
}

fn extract_legacy(http: &Http, id: &str, url: &str) -> Result<Extracted, String> {
    let page = http.get(&format!("{CONTENT_API}/{id}/details/web-v1.json"), &[])?;
    if page.status == 404 {
        return Err("MLB has no video with this id".into());
    }
    if page.status >= 400 {
        return Err(format!("MLB returned HTTP {} for this video", page.status));
    }
    let video: Value = serde_json::from_str(&page.body)
        .map_err(|e| format!("MLB sent an unreadable video description: {e}"))?;
    from_feed(&video, &video, id, url)
}

fn parse_u32(v: &Value) -> Option<u32> {
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

fn from_feed(video: &Value, feed: &Value, fallback_id: &str, url: &str) -> Result<Extracted, String> {
    let mut formats: Vec<Format> = Vec::new();
    for pb in feed["playbacks"].as_array().map(Vec::as_slice).unwrap_or_default() {
        let name = pb["name"].as_str().unwrap_or("direct");
        if name == "trickplay" {
            continue;
        }
        let Some(pb_url) = pb["url"].as_str().filter(|u| u.starts_with("http")) else {
            continue;
        };
        if formats.iter().any(|f| f.url == pb_url) {
            continue;
        }
        let ext = determine_ext(pb_url, "mp4");
        if ext == "m3u8" {
            formats.push(hls_format(pb_url));
            continue;
        }
        if !matches!(ext.as_str(), "mp4" | "3gp" | "mov" | "webm") {
            continue;
        }
        let mut f = file_format(name, pb_url, &ext);
        f.height = parse_u32(&pb["height"]);
        if let Some(c) = NAME_DIMS.captures(name) {
            f.bitrate = c[1].parse::<u64>().ok().map(|k| k * 1000);
            f.height = f.height.or_else(|| c[3].parse().ok());
        }
        if let Some(c) = URL_DIMS.captures(pb_url) {
            f.height = f.height.or_else(|| c[2].parse().ok());
            f.fps = c[3].parse().ok();
            f.bitrate = f.bitrate.or_else(|| c[4].parse::<u64>().ok().map(|k| k * 1000));
        }
        formats.push(f);
    }
    if formats.is_empty() {
        return Err("This MLB video has no playable stream".into());
    }

    let lang = video["language"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or("en")
        .to_ascii_lowercase();
    let mut subtitles: Vec<Subtitle> = Vec::new();
    let mut push_sub = |sub_url: &str| {
        if !sub_url.starts_with("http") || subtitles.iter().any(|s| s.url == sub_url) {
            return;
        }
        let ext = determine_ext(sub_url, "");
        if matches!(ext.as_str(), "vtt" | "srt") {
            subtitles.push(Subtitle {
                lang: lang.clone(),
                name: lang.clone(),
                url: sub_url.to_string(),
                ext,
                auto: false,
            });
        }
    };
    for cc in feed["closedCaptions"].as_array().map(Vec::as_slice).unwrap_or_default() {
        if let Some(u) = cc.as_str() {
            push_sub(u);
        }
    }
    for kw in feed["keywordsAll"].as_array().map(Vec::as_slice).unwrap_or_default() {
        if kw["type"].as_str().is_some_and(|t| t.starts_with("closed_captions_location_"))
            && let Some(u) = kw["value"].as_str()
        {
            push_sub(u);
        }
    }

    let thumbnail = feed["image"]["cuts"]
        .as_array()
        .and_then(|cuts| {
            cuts.iter()
                .filter_map(|c| {
                    let src = c["src"].as_str().filter(|u| u.starts_with("https://"))?;
                    let w = parse_u32(&c["width"]).unwrap_or(0);
                    Some((w, src))
                })
                .max_by_key(|(w, _)| *w)
                .map(|(_, s)| s.to_string())
        });

    let id = video["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_id)
        .to_string();
    let title = ["title", "headline"]
        .iter()
        .find_map(|k| video[k].as_str().map(str::trim).filter(|s| !s.is_empty()))
        .map(clean_html)
        .unwrap_or_else(|| format!("MLB video {id}"));
    let duration = feed["duration"]
        .as_str()
        .and_then(parse_duration)
        .filter(|&d| d > 0.0)
        .map(|d| d.round() as u64);

    Ok(Extracted::Media(Media {
        id,
        title,
        uploader: None,
        duration,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail,
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;

    const GRAPHQL_VIDEO: &str = r#"{
        "id": "6c223591-744b-4248-a64c-68d5a287388f",
        "title": "Drew Burress&#39;s big day",
        "feeds": [{
            "duration": "00:00:28",
            "closedCaptions": ["https://mlb-cuts-diamond.mlb.com/FORGE/WEBVTT/2026/09/04/CC.c3po.vtt"],
            "image": {"cuts": [
                {"width": 640, "src": "https://img.mlbstatic.com/small.jpg"},
                {"width": 1280, "src": "https://img.mlbstatic.com/large.jpg"}
            ]},
            "playbacks": [
                {"name": "hlsCloud", "url": "https://milb-cuts-diamond.mlb.com/asset.m3u8"},
                {"name": "mp4Avc", "url": "https://milb-cuts-diamond.mlb.com/asset_1280x720_59_4000K.mp4"},
                {"name": "trickplay", "url": "https://milb-cuts-diamond.mlb.com/05s.%.jpg"}
            ]
        }]
    }"#;

    #[test]
    fn hosts_and_targets() {
        assert!(matches("www.mlb.com") && matches("m.mlb.com") && !matches("notmlb.com"));
        assert_eq!(
            parse_target("https://www.mlb.com/video/drew-burress-flirts-with-cycle"),
            Some(Target::Slug("drew-burress-flirts-with-cycle".into()))
        );
        assert_eq!(
            parse_target("https://www.mlb.com/mariners/video/ackley-s-spectacular-catch-c34698933"),
            Some(Target::Slug("ackley-s-spectacular-catch-c34698933".into()))
        );
        assert_eq!(
            parse_target("https://www.mlb.com/mariners/video/ackley-s-spectacular-catch/c-34698933"),
            Some(Target::LegacyId("34698933".into()))
        );
        assert_eq!(
            parse_target("http://m.mlb.com/shared/video/embed/embed.html?content_id=35692085"),
            Some(Target::LegacyId("35692085".into()))
        );
        assert_eq!(
            parse_target("https://www.mlb.com/tv/g747039/vd22541c4"),
            Some(Target::Tv)
        );
        assert_eq!(parse_target("https://www.mlb.com/video/topic/highlights"), None);
        assert_eq!(parse_target("https://www.mlb.com/news/some-story"), None);
    }

    #[test]
    fn parses_graphql_feed_and_captions() {
        let v: Value = serde_json::from_str(GRAPHQL_VIDEO).unwrap();
        let feed = &v["feeds"][0];
        let Extracted::Media(m) = from_feed(&v, feed, "slug", "https://www.mlb.com/video/slug").unwrap() else {
            panic!()
        };
        assert_eq!(m.title, "Drew Burress's big day");
        assert_eq!(m.duration, Some(28));
        assert_eq!(m.thumbnail.as_deref(), Some("https://img.mlbstatic.com/large.jpg"));
        assert_eq!(m.subtitles.len(), 1);
        assert_eq!(m.subtitles[0].ext, "vtt");
        assert_eq!(m.formats.len(), 2);
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert_eq!(m.formats[1].height, Some(720));
        assert_eq!(m.formats[1].fps, Some(59));
        assert_eq!(m.formats[1].bitrate, Some(4_000_000));
    }

    #[test]
    fn parses_legacy_feed_and_skips_rtsp() {
        let v: Value = serde_json::from_str(r#"{
            "id": "34698933",
            "title": "Ackley's catch",
            "duration": "00:01:06",
            "language": "EN",
            "playbacks": [
                {"name": "3GP_H264_200K_320X240", "url": "rtsp://example/a.3gp"},
                {"name": "FLASH_1800K_960X540", "width": "960", "height": "540", "url": "https://mediadownloads.mlb.com/1800K.mp4"},
                {"name": "HTTP_CLOUD_WIRED", "url": "https://mediadownloads.mlb.com/master.m3u8"}
            ]
        }"#).unwrap();
        let Extracted::Media(m) = from_feed(&v, &v, "34698933", "https://www.mlb.com/video/x/c-34698933").unwrap() else {
            panic!()
        };
        assert_eq!(m.duration, Some(66));
        assert_eq!(m.formats.len(), 2);
        assert_eq!(m.formats[0].height, Some(540));
        assert_eq!(m.formats[0].bitrate, Some(1_800_000));
        assert_eq!(m.formats[1].protocol, Protocol::Hls);
    }

    #[test]
    fn empty_playbacks_error() {
        assert!(from_feed(&serde_json::json!({}), &serde_json::json!({"playbacks": []}), "1", "u").is_err());
    }
}
