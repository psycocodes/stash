//! Zoom public cloud recordings (`*.zoom.us/rec/play/<id>`, `*.zoom.us/rec/share/<id>`,
//! `/recording/...`) and Zoom Clips (`*.zoom.us/clips/share/<id>`).
//!
//! Public recordings read `meetingId`/`fileId` from `window.__data__` in the Zoom page HTML,
//! resolve share links via `/nws/recording/1.0/play/share-info/<meetingId>`, and fetch the
//! CloudFront-signed MP4s and VTT tracks from `/nws/recording/1.0/play/info/<fileId>`.
//! Passcode-protected, email-gated, and expired recordings fail honestly without bypass.
//! Zoom Clips fetch `/nws/marvel/2.0/clips/share/<id>` on `zoomclips.zoom.us` and return the
//! HLS stream with any CloudFront cookies set by the API response.
//!
//! Independent implementation; yt-dlp's `zoom.py` (Unlicense) was read for the API endpoints,
//! `share-info` / `play/info` flow, `viewResolvtions` field names and `Referer` header,
//! omitting password/passcode submission.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "zoom";

static REC_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/rec(?:ording)?/(play|share)/([\w.-]+)").unwrap());
static CLIP_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/clips/share/([\w.-]+)").unwrap());
static MEETING_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bmeetingId\s*:\s*['"]([^'"]*)['"]"#).unwrap());
static FILE_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bfileId\s*:\s*['"]([^'"]*)['"]"#).unwrap());
static RES_IN_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"_(\d+)x(\d+)\.mp4").unwrap());

pub fn matches(host: &str) -> bool {
    host == "zoom.us" || host.ends_with(".zoom.us")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Recording {
        base_url: String,
        kind: String,
        id: String,
        start_time: Option<String>,
    },
    Clip {
        id: String,
    },
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    if let Some(c) = CLIP_PATH.captures(u.path()) {
        return Some(Target::Clip { id: c[1].to_string() });
    }
    if let Some(c) = REC_PATH.captures(u.path()) {
        let base_url = format!("{}://{}/", u.scheme(), host);
        let start_time = u.query_pairs().find(|(k, _)| k == "startTime").map(|(_, v)| v.into_owned());
        return Some(Target::Recording {
            base_url,
            kind: c[1].to_string(),
            id: c[2].to_string(),
            start_time,
        });
    }
    None
}

fn check_accessible(html: &str) -> Result<(), String> {
    if html.contains("id=\"password_form\"") || html.contains("id='password_form'") || html.contains("name=\"password_form\"") {
        return Err("This Zoom recording is protected by a passcode".into());
    }
    Ok(())
}

fn parse_recording_info(video_id: &str, base_url: &str, webpage_url: &str, data: &Value) -> Result<Media, String> {
    let res = &data["result"];
    if res.is_null() || res["componentName"].as_str() == Some("play-forbidden") {
        let msg = res["message"]
            .as_str()
            .or_else(|| data["errorMessage"].as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("This Zoom recording is unavailable or requires sign-in");
        return Err(format!("Zoom says: {msg}"));
    }

    let headers = vec![("Referer".to_string(), base_url.to_string())];
    let mut formats: Vec<Format> = Vec::new();
    let has_combined = res["viewMp4WithshareUrl"].as_str().is_some_and(|u| u.starts_with("http"));

    if let Some(u) = res["viewMp4WithshareUrl"].as_str().filter(|u| u.starts_with("http")) {
        let mut f = file_format("view_with_share", u, "mp4");
        if let Some(c) = RES_IN_URL.captures(u) {
            f.height = c[2].parse().ok();
        }
        f.preferred = true;
        f.headers = headers.clone();
        formats.push(f);
    }

    if let Some(u) = res["viewMp4Url"].as_str().filter(|u| u.starts_with("http")) {
        let mut f = file_format("view", u, "mp4");
        f.height = res
            .pointer("/viewResolvtions/1")
            .and_then(Value::as_u64)
            .map(|h| h as u32)
            .filter(|&h| h > 0);
        f.preferred = !has_combined;
        f.headers = headers.clone();
        formats.push(f);
    }

    if let Some(u) = res["shareMp4Url"].as_str().filter(|u| u.starts_with("http")) {
        let mut f = file_format("share", u, "mp4");
        f.height = res
            .pointer("/shareResolvtions/1")
            .and_then(Value::as_u64)
            .map(|h| h as u32)
            .filter(|&h| h > 0);
        f.preferred = false;
        f.headers = headers;
        formats.push(f);
    }

    if formats.is_empty() {
        let msg = res["message"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("Zoom returned no playable recording URLs");
        return Err(msg.to_string());
    }

    let base = url::Url::parse(base_url).ok();
    let mut subtitles = Vec::new();
    for (field, name) in [("ccUrl", "Closed Captions"), ("transcriptUrl", "Transcript")] {
        if let Some(raw) = res[field].as_str().filter(|s| !s.is_empty())
            && let Some(abs) = base.as_ref().and_then(|b| b.join(raw).ok())
        {
            subtitles.push(Subtitle {
                lang: "en".into(),
                name: name.into(),
                url: abs.into(),
                ext: "vtt".into(),
                auto: false,
            });
        }
    }

    let title = res
        .pointer("/meet/topic")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(video_id)
        .to_string();

    Ok(Media {
        id: video_id.to_string(),
        title,
        uploader: None,
        duration: res["duration"].as_u64().filter(|&d| d > 0),
        extractor: NAME.into(),
        webpage_url: webpage_url.to_string(),
        thumbnail: None,
        formats,
        subtitles,
        filename: None, live: false,
    })
}

fn parse_clip(clip_id: &str, url: &str, data: &Value, cookies: &str) -> Result<Media, String> {
    let res = &data["result"];
    let info = &res["mediaInfo"];
    let play_url = info["playUrl"]
        .as_str()
        .filter(|u| u.starts_with("http"))
        .ok_or_else(|| {
            data["errorMessage"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|m| format!("Zoom Clip error: {m}"))
                .unwrap_or_else(|| "Zoom Clip returned no playable stream".into())
        })?;

    let mut fmt = hls_format(play_url);
    fmt.headers.push(("Referer".into(), "https://zoom.us/".into()));
    if !cookies.is_empty() {
        fmt.headers.push(("Cookie".into(), cookies.to_string()));
    }

    let title = info["mediaTopic"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(clip_id)
        .to_string();

    Ok(Media {
        id: clip_id.to_string(),
        title,
        uploader: info["ownerName"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string),
        duration: info["mediaDuration"].as_u64().filter(|&d| d > 0),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: info
            .pointer("/playThumbnail/thumbnailUrls/0")
            .and_then(Value::as_str)
            .filter(|u| u.starts_with("http"))
            .map(str::to_string),
        formats: vec![fmt],
        subtitles: vec![],
        filename: None, live: false,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match target(url).ok_or("Unsupported Zoom link: expected <host>.zoom.us/rec/play|share/<id> or /clips/share/<id>")? {
        Target::Clip { id } => {
            let api = format!("https://zoomclips.zoom.us/nws/marvel/2.0/clips/share/{id}");
            let page = http.get(&api, &[])?;
            if page.status >= 400 {
                return Err(format!("Zoom Clips answered HTTP {} for {id}", page.status));
            }
            let data: Value = serde_json::from_str(&page.body).map_err(|e| format!("invalid Zoom Clips JSON: {e}"))?;
            Ok(Extracted::Media(parse_clip(&id, url, &data, &page.cookies)?))
        }
        Target::Recording { base_url, kind, id, start_time } => {
            let mut play_url = url.to_string();
            let mut continue_mode = false;
            let mut carry_cookies = String::new();

            if kind == "share" {
                let share_page = http.get(url, &[])?;
                if share_page.status >= 400 {
                    return Err(format!("Zoom answered HTTP {} for this recording", share_page.status));
                }
                check_accessible(&share_page.body)?;
                let meeting_id = MEETING_ID
                    .captures(&share_page.body)
                    .map(|c| c[1].to_string())
                    .filter(|s| !s.is_empty())
                    .ok_or("Zoom share page gave no meeting ID (recording may require sign-in or have expired)")?;
                let mut hdrs = vec![("Referer", url)];
                if !share_page.cookies.is_empty() {
                    hdrs.push(("Cookie", share_page.cookies.as_str()));
                }
                let share_info = http
                    .get_json(&format!("{base_url}nws/recording/1.0/play/share-info/{meeting_id}"), &hdrs)
                    .map_err(|e| format!("Zoom share-info error: {e}"))?;
                let sres = &share_info["result"];
                if sres["componentName"].as_str() == Some("play-forbidden") {
                    let msg = sres["message"].as_str().unwrap_or("This Zoom recording is unavailable");
                    return Err(format!("Zoom says: {msg}"));
                }
                let redirect_path = sres["redirectUrl"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .ok_or("Zoom share-info gave no recording redirect")?;
                let base = url::Url::parse(&base_url).map_err(|e| e.to_string())?;
                let mut next = base.join(redirect_path).map_err(|e| e.to_string())?;
                if let Some(st) = &start_time {
                    next.query_pairs_mut().append_pair("startTime", st);
                }
                play_url = next.into();
                continue_mode = true;
                carry_cookies = share_page.cookies;
            }

            let play_hdrs: Vec<(&str, &str)> = if carry_cookies.is_empty() {
                vec![]
            } else {
                vec![("Cookie", carry_cookies.as_str())]
            };
            let play_page = http.get(&play_url, &play_hdrs)?;
            if play_page.status >= 400 {
                return Err(format!("Zoom answered HTTP {} for this recording", play_page.status));
            }
            check_accessible(&play_page.body)?;
            let file_id = FILE_ID
                .captures(&play_page.body)
                .map(|c| c[1].to_string())
                .filter(|s| !s.is_empty())
                .ok_or("Zoom recording gave no file ID (it may require email authentication or have expired)")?;

            let mut info_url = url::Url::parse(&format!("{base_url}nws/recording/1.0/play/info/{file_id}")).map_err(|e| e.to_string())?;
            if continue_mode {
                info_url.query_pairs_mut().append_pair("continueMode", "true");
            }
            if let Some(st) = &start_time {
                info_url.query_pairs_mut().append_pair("startTime", st);
            }
            let mut info_hdrs = vec![("Referer", play_page.final_url.as_str())];
            let cookies = if !play_page.cookies.is_empty() {
                play_page.cookies.as_str()
            } else {
                carry_cookies.as_str()
            };
            if !cookies.is_empty() {
                info_hdrs.push(("Cookie", cookies));
            }
            let info = http
                .get_json(info_url.as_str(), &info_hdrs)
                .map_err(|e| format!("Zoom play-info error: {e}"))?;
            Ok(Extracted::Media(parse_recording_info(&id, &base_url, url, &info)?))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_targets() {
        assert_eq!(
            target("https://cityofdetroit.zoom.us/rec/share/VjE-5kW?startTime=120"),
            Some(Target::Recording {
                base_url: "https://cityofdetroit.zoom.us/".into(),
                kind: "share".into(),
                id: "VjE-5kW".into(),
                start_time: Some("120".into()),
            })
        );
        assert_eq!(
            target("https://ffgolf.zoom.us/rec/play/abc.xyz"),
            Some(Target::Recording {
                base_url: "https://ffgolf.zoom.us/".into(),
                kind: "play".into(),
                id: "abc.xyz".into(),
                start_time: None,
            })
        );
        assert_eq!(
            target("https://zoom.us/clips/share/6YEG4i_qS0eiT7UH9zPeYw"),
            Some(Target::Clip {
                id: "6YEG4i_qS0eiT7UH9zPeYw".into(),
            })
        );
    }

    #[test]
    fn parses_recording_and_forbidden_fixtures() {
        let ok: Value = serde_json::from_str(
            r#"{
                "status": true,
                "result": {
                    "meet": {"topic": "Detroit Revenue Conference"},
                    "duration": 7299,
                    "viewMp4Url": "https://ssrweb.zoom.us/v_640x360.mp4",
                    "viewResolvtions": [640, 360],
                    "shareMp4Url": "https://ssrweb.zoom.us/s_1920x1200.mp4",
                    "shareResolvtions": [1920, 1200],
                    "viewMp4WithshareUrl": "https://ssrweb.zoom.us/Recording_1920x1200.mp4",
                    "ccUrl": "/rec/play/vtt?type=cc&fid=1",
                    "transcriptUrl": null
                }
            }"#,
        )
        .unwrap();
        let m = parse_recording_info("VjE", "https://cityofdetroit.zoom.us/", "https://cityofdetroit.zoom.us/rec/share/VjE", &ok).unwrap();
        assert_eq!(m.title, "Detroit Revenue Conference");
        assert_eq!(m.duration, Some(7299));
        assert_eq!(m.formats.len(), 3);
        assert_eq!(m.formats[0].id, "view_with_share");
        assert_eq!(m.formats[0].height, Some(1200));
        assert!(m.formats[0].preferred);
        assert_eq!(m.formats[1].height, Some(360));
        assert!(!m.formats[1].preferred);
        assert_eq!(m.subtitles.len(), 1);
        assert_eq!(m.subtitles[0].url, "https://cityofdetroit.zoom.us/rec/play/vtt?type=cc&fid=1");

        let forbidden: Value = serde_json::from_str(
            r#"{"status": true, "result": {"componentName": "play-forbidden", "message": "This recording has expired."}}"#,
        )
        .unwrap();
        let err = parse_recording_info("x", "https://ffgolf.zoom.us/", "https://ffgolf.zoom.us/rec/play/x", &forbidden).unwrap_err();
        assert!(err.contains("expired"));
    }

    #[test]
    fn parses_clip_fixture() {
        let json: Value = serde_json::from_str(
            r#"{
                "status": true,
                "result": {
                    "mediaInfo": {
                        "mediaTopic": "Test Clip",
                        "ownerName": "Hans Müller",
                        "mediaDuration": 12,
                        "playUrl": "https://us04file-paa.zoom.us/file/abc/Clip.m3u8",
                        "playThumbnail": {"thumbnailUrls": ["https://file.zoom.us/thumb.jpg"]}
                    }
                }
            }"#,
        )
        .unwrap();
        let m = parse_clip("6YEG", "https://zoom.us/clips/share/6YEG", &json, "CloudFront-Policy=abc").unwrap();
        assert_eq!(m.title, "Test Clip");
        assert_eq!(m.uploader.as_deref(), Some("Hans Müller"));
        assert_eq!(m.duration, Some(12));
        assert_eq!(m.formats[0].headers, vec![("Referer".into(), "https://zoom.us/".into()), ("Cookie".into(), "CloudFront-Policy=abc".into())]);
    }
}
