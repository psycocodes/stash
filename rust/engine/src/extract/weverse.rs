//! Weverse videos that play without an account: past lives and VOD posts (`weverse.io/<artist>/live/<id>`)
//! and media posts (`/<artist>/media/<id>`). YouTube-embedding media posts are handed to YouTube.
//! Membership-only and paid posts, lives still on air or without a replay, image posts and moments
//! are refused.
//!
//! The web app's API (`global.apis.naver.com/weverse/wevweb`) answers a logged-out client for public
//! posts when each request carries the web client's HMAC stamp (a fixed key shipped in the page's
//! JavaScript, not a per-session challenge); `/preview` returns the post, `inKey` the VOD key, and
//! NAVER's `rmcnmv` player API the progressive MP4 renditions (144p–1080p) and captions.
//!
//! Independent implementation; yt-dlp's `weverse.py` (Unlicense) was read for the endpoints, the
//! query and the stamp. Its login, token-refresh, HLS and DRM-preview paths are not ported: DRM
//! content (30-second previews) fails with a plain error.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use aws_lc_rs::hmac;
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

pub const NAME: &str = "weverse";

const API: &str = "https://global.apis.naver.com/weverse/wevweb";
/// The web client's public request-stamp key and app id (read from its JavaScript).
const SIGNING_KEY: &[u8] = b"1b9cb6378d959b45714bec49971ade22e6e24e42";
const APP_ID: &str = "be4d79eb8fc7bd008ee82c8ec4ff6fd4";
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn matches(host: &str) -> bool {
    matches!(host, "weverse.io" | "www.weverse.io" | "m.weverse.io")
}

/// `(artist, post id)` of `/<artist>/live/<id>` and `/<artist>/media/<id>` (ids like `0-107323480`).
fn post_ref(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        [artist, "live" | "media", id, ..] if !artist.is_empty() && !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit() || b == b'-') => {
            Some((artist.to_string(), id.to_string()))
        }
        _ => None,
    }
}

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i as u32)));
        for i in 0..4 {
            out.push(if i <= chunk.len() { B64[((n >> (18 - 6 * i)) & 0x3f) as usize] as char } else { '=' });
        }
    }
    out
}

/// `wmd`: base64 of HMAC-SHA1 over the first 255 bytes of the path-with-query plus the timestamp.
fn stamp(path: &str, ts_ms: u128) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, SIGNING_KEY);
    let end = path.char_indices().map(|(i, _)| i).chain([path.len()]).take_while(|&i| i <= 255).last().unwrap_or(0);
    base64_encode(hmac::sign(&key, format!("{}{ts_ms}", &path[..end]).as_bytes()).as_ref())
}

fn now_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

/// A random UUID-shaped device id (the API wants one; it is not an account or a login).
fn device_id() -> String {
    let mut b = [0u8; 16];
    let _ = aws_lc_rs::rand::fill(&mut b);
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

fn call(http: &Http, ep: &str, body: Option<&Value>, device: &str) -> Result<Value, String> {
    let sep = if ep.contains('?') { '&' } else { '?' };
    let path = format!("{ep}{sep}appId={APP_ID}&language=en&os=WEB&platform=WEB&wpf=pc");
    let ts = now_ms();
    let wmd = url::form_urlencoded::byte_serialize(stamp(&path, ts).as_bytes()).collect::<String>();
    let url = format!("{API}{path}&wmsgpad={ts}&wmd={wmd}");
    let headers = [("Accept", "application/json"), ("Origin", "https://weverse.io"), ("Referer", "https://weverse.io/"), ("WEV-device-Id", device)];
    let page = match body {
        Some(b) => {
            let mut h = headers.to_vec();
            h.push(("Content-Type", "application/json"));
            http.post(&url, &h, &b.to_string())?
        }
        None => http.get(&url, &headers)?,
    };
    match page.status {
        403 | 401 => Err("This Weverse content needs a sign-in (members or paid only)".into()),
        404 => Err("Weverse has no such post".into()),
        s if s >= 400 => Err(format!("Weverse returned HTTP {s}")),
        _ => serde_json::from_str(&page.body).map_err(|e| format!("Weverse's API gave invalid JSON: {e}")),
    }
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let (_artist, id) = post_ref(url).ok_or("Unsupported Weverse link: expected weverse.io/<artist>/live/<id> or /media/<id>")?;
    let device = device_id();
    let post = call(http, &format!("/post/v1.0/post-{id}/preview?fieldSet=postV1"), None, &device)?;
    let video = match check_post(&post)? {
        PostKind::Video(v) => v,
        PostKind::Youtube(yt) => return super::extract(http, &format!("https://www.youtube.com/watch?v={yt}"), opts),
    };
    let api_id = video["videoId"].as_u64().ok_or("Weverse gave no video id for this post")?;
    let infra = video["infraVideoId"].as_str().ok_or("Weverse gave no media id for this post")?;
    let key = call(http, &format!("/video/v1.1/vod/{api_id}/inKey?preview=false"), Some(&json!({})), &device)?;
    let in_key = key["inKey"].as_str().ok_or("Weverse gave no playback key for this post")?;
    let nonce = now_ms().to_string();
    let pid = device_id();
    let play_url = url::Url::parse_with_params(
        &format!("https://global.apis.naver.com/rmcnmv/rmcnmv/vod/play/v2.0/{infra}"),
        &[
            ("key", in_key),
            ("sid", video["serviceId"].as_str().unwrap_or("2070")),
            ("pid", pid.as_str()),
            ("nonce", nonce.as_str()),
            ("devt", "html5_pc"),
            ("prv", "N"),
            ("aup", "N"),
            ("stpb", "N"),
            ("cpl", "en"),
            ("env", "prod"),
            ("lc", "en"),
            ("adi", r#"[{"adSystem":"null"}]"#),
            ("adu", "/"),
        ],
    )
    .map_err(|e| e.to_string())?;
    let play = http.get_json(play_url.as_str(), &[("Origin", "https://weverse.io"), ("Referer", "https://weverse.io/")])?;
    media_from(&post, video, &play, &id, url)
}

#[derive(Debug, PartialEq)]
enum PostKind<'a> {
    Video(&'a Value),
    Youtube(&'a str),
}

/// The post's `extension.video` once the post is a replayable, public VOD, or an embedded YouTube id.
fn check_post(post: &Value) -> Result<PostKind<'_>, String> {
    let video = &post["extension"]["video"];
    if !video.is_object() {
        return match post["extension"]["youtube"]["youtubeVideoId"].as_str() {
            Some(y) => Ok(PostKind::Youtube(y)),
            None => Err("This Weverse post has no video (moments, photos and text posts are not supported)".into()),
        };
    }
    if video["paid"] == true || video["membershipOnly"] == true {
        return Err("This Weverse video is for members or paid viewers only".into());
    }
    if video["type"] == "LIVE" {
        return Err(match video["status"].as_str() {
            Some("STANDBY" | "DELAY") => "This Weverse live has not started yet".into(),
            Some("DONE") => "This Weverse live has ended and no replay is available".to_string(),
            _ => "Live Weverse streams are not supported; wait for the replay".to_string(),
        });
    }
    Ok(PostKind::Video(video))
}

fn media_from(post: &Value, video: &Value, play: &Value, id: &str, url: &str) -> Result<Extracted, String> {
    let drm = play["meta"]["provider"]["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case("drm"));
    if drm {
        return Err("This Weverse video is DRM-protected".into());
    }
    let mut formats: Vec<Format> = Vec::new();
    for v in play["videos"]["list"].as_array().into_iter().flatten() {
        let Some(src) = v["source"].as_str().filter(|s| s.starts_with("https://")) else { continue };
        let opt = &v["encodingOption"];
        let vkbps = v["bitrate"]["video"].as_f64();
        let akbps = v["bitrate"]["audio"].as_f64();
        let mut f = file_format(opt["id"].as_str().unwrap_or("mp4"), src, "mp4");
        f.height = opt["height"].as_u64().map(|h| h as u32);
        f.vcodec = vkbps.is_none_or(|b| b > 0.0).then(|| v["type"].as_str().unwrap_or("avc1").into());
        f.acodec = akbps.is_none_or(|b| b > 0.0).then(|| "mp4a".into());
        f.filesize = v["size"].as_u64();
        let kbps = vkbps.unwrap_or(0.0) + akbps.unwrap_or(0.0);
        f.bitrate = (kbps > 0.0).then_some((kbps * 1000.0) as u64);
        formats.push(f);
    }
    if formats.is_empty() {
        return Err("Weverse gave no playable renditions for this video".into());
    }
    let subtitles = play["captions"]["list"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let src = c["source"].as_str().filter(|s| s.starts_with("https://"))?;
            let locale = c["locale"].as_str().map(str::to_string).or_else(|| {
                let l = c["language"].as_str()?;
                Some(c["country"].as_str().map_or(l.to_string(), |k| format!("{l}_{k}")))
            })?;
            let kind = c["type"].as_str().unwrap_or("");
            let ext = src.split(['?', '#']).next()?.rsplit_once('.').map_or("vtt", |(_, e)| e).to_ascii_lowercase();
            Some(Subtitle {
                lang: if kind == "fan" { format!("{locale}-fan") } else { locale },
                name: c["label"].as_str().unwrap_or("").into(),
                url: src.into(),
                ext,
                auto: kind == "auto",
            })
        })
        .collect();
    let s = |v: &Value| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    Ok(Extracted::Media(Media {
        id: id.into(),
        title: s(&post["extension"]["mediaInfo"]["title"]).or_else(|| s(&post["title"])).unwrap_or_else(|| id.into()),
        uploader: s(&post["author"]["profileName"]).or_else(|| s(&post["community"]["communityName"])),
        duration: video["playTime"].as_f64().map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: s(&video["thumb"]).filter(|t| t.starts_with("https://")),
        formats,
        subtitles,
        filename: None,
        live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refs() {
        assert!(matches("weverse.io") && !matches("weverse.example.com"));
        assert_eq!(post_ref("https://weverse.io/billlie/live/0-107323480"), Some(("billlie".into(), "0-107323480".into())));
        assert_eq!(post_ref("https://weverse.io/billlie/media/3-102914520?hl=en"), Some(("billlie".into(), "3-102914520".into())));
        assert_eq!(post_ref("https://weverse.io/billlie/artist/2-1"), None);
        assert_eq!(post_ref("https://weverse.io/billlie/live/abc"), None);
    }

    /// Checked against Python's `hmac`/`hashlib` on the same input.
    #[test]
    fn stamp_matches_reference() {
        assert_eq!(stamp("/post/v1.0/post-0-1?fieldSet=postV1", 1_700_000_000_000), "YSRMy11Y5+5hoNKp3ZMPovp51mw=");
        // Only the first 255 bytes are signed.
        let long = "/a?".to_string() + &"x".repeat(400);
        assert_eq!(stamp(&long, 1), stamp(&(long[..255].to_string() + "yyyy"), 1));
    }

    /// Trimmed from the preview answer for post 0-107323480 (2026-12-16).
    fn post() -> Value {
        json!({"postId": "0-107323480", "title": "행복한 평이루💜", "author": {"profileName": "Billlie"},
            "extension": {"video": {"videoId": 28593, "type": "VOD", "paid": false, "membershipOnly": false, "playTime": 3102,
                "infraVideoId": "41EECF39", "thumb": "https://phinf.wevpstatic.net/x.JPEG"}}})
    }

    /// Trimmed from the `rmcnmv` play answer for the same video.
    fn play() -> Value {
        json!({"meta": {"provider": {"name": "NAVER"}}, "videos": {"list": [
            {"id": "A1", "type": "avc1", "size": 210139064, "encodingOption": {"id": "270P_480_400_96", "height": 270}, "bitrate": {"video": 443.0, "audio": 96.0},
             "source": "https://weverse-rmcnmv.akamaized.net/c/read/v2/a.mp4?__gda__=1_x"},
            {"id": "D8", "type": "avc1", "size": 831195630, "encodingOption": {"id": "720P_1280_2500_192", "height": 720}, "bitrate": {"video": 1947.0, "audio": 192.0},
             "source": "https://weverse-rmcnmv.akamaized.net/c/read/v2/b.mp4?__gda__=1_y"}]},
            "captions": {"list": [
                {"locale": "en_US", "label": "English", "type": "", "source": "https://cdn.example/cap/en.vtt"},
                {"language": "ko", "country": "KR", "type": "auto", "source": "https://cdn.example/cap/ko.ttml?x=1"}]}})
    }

    #[test]
    fn renditions_and_captions() {
        let p = post();
        let PostKind::Video(v) = check_post(&p).unwrap() else { panic!() };
        let Extracted::Media(m) = media_from(&p, v, &play(), "0-107323480", "u").unwrap() else { panic!() };
        assert_eq!((m.title.as_str(), m.duration, m.uploader.as_deref()), ("행복한 평이루💜", Some(3102), Some("Billlie")));
        assert_eq!(m.formats.iter().map(|f| f.height).collect::<Vec<_>>(), [Some(270), Some(720)]);
        assert_eq!(m.formats[1].bitrate, Some(2_139_000));
        assert_eq!(m.formats[1].filesize, Some(831_195_630));
        assert_eq!(m.subtitles.len(), 2);
        assert_eq!((m.subtitles[0].lang.as_str(), m.subtitles[0].ext.as_str(), m.subtitles[0].auto), ("en_US", "vtt", false));
        assert_eq!((m.subtitles[1].lang.as_str(), m.subtitles[1].ext.as_str(), m.subtitles[1].auto), ("ko_KR", "ttml", true));
        // Silent videos report audio bitrate 0.0 and must clear acodec so finalise validation matches.
        let mut silent = play();
        silent["videos"]["list"][0]["bitrate"]["audio"] = json!(0.0);
        let Extracted::Media(ms) = media_from(&p, v, &silent, "0-107323480", "u").unwrap() else { panic!() };
        assert_eq!(ms.formats[0].acodec, None);
        assert_eq!(ms.formats[1].acodec.as_deref(), Some("mp4a"));
    }

    #[test]
    fn refusals() {
        let mut p = post();
        p["extension"]["video"]["membershipOnly"] = json!(true);
        assert!(check_post(&p).unwrap_err().contains("members"));
        let mut p = post();
        p["extension"]["video"]["type"] = json!("LIVE");
        p["extension"]["video"]["status"] = json!("ONAIR");
        assert!(check_post(&p).unwrap_err().contains("Live Weverse"));
        p["extension"]["video"]["status"] = json!("DONE");
        assert!(check_post(&p).unwrap_err().contains("no replay"));
        let yt = json!({"extension": {"youtube": {"youtubeVideoId": "e-C9wLSQs6o"}}});
        assert_eq!(check_post(&yt), Ok(PostKind::Youtube("e-C9wLSQs6o")));
        assert!(check_post(&json!({"extension": {}})).is_err());
        let mut drm = play();
        drm["meta"]["provider"]["name"] = json!("DRM");
        assert!(media_from(&post(), &post()["extension"]["video"], &drm, "i", "u").unwrap_err().contains("DRM"));
        assert!(media_from(&post(), &post()["extension"]["video"], &json!({}), "i", "u").is_err());
    }
}
