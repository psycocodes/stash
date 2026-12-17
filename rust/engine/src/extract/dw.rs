//! Deutsche Welle videos (`dw.com/<lang>/<slug>/video-<id>`), audio/podcast pages
//! (`dw.com/<lang>/<slug>/audio-<id>`), live TV channels (`dw.com/<lang>/live-tv/channel-<name>`),
//! and legacy/short links (`p.dw.com/p/<code>`, `/<lang>/.../av-<id>`) that redirect to them.
//!
//! DW's old `/av-<id>` hidden-input and SMIL endpoints were retired; current pages load their
//! metadata and media URLs from DW's public `/graph-api/<lang>/content/(video|audio)/<id>` and
//! `/graph-api/<lang>/livestream/<channel>` JSON endpoints. Videos provide an Akamai HLS master
//! (`hlsVideoSrc`, up to 1080p) with an optional WebVTT subtitle list (and Open Graph MP4 fallback
//! when `hlsVideoSrc` is absent); audio pages provide a direct MP3 (`mp3Src`); live TV channels
//! provide a plain unencrypted HLS master (`hlsVideoSrc`). Articles (`a-<id>`) and section pages
//! are not supported.
//!
//! Independent implementation; yt-dlp's `dw.py` (Unlicense, marked `_WORKING = False`) was read
//! for historical URL shapes. Verified live on 2026-12-15:
//! - Video `www.dw.com/en/us-and-india-strike-enormous-trade-deal/video-80230988` and
//!   `www.dw.com/en/university-graduates-struggle-to-find-jobs-across-europe/video-80144664`:
//!   `/graph-api/en/content/video/<id>` returned 200 JSON with `hlsVideoSrc`, `duration`,
//!   `posterImageUrl` (and `subtitles` on `80144664`); the HLS master returned `#EXTM3U` with
//!   variants up to 1080p, and the `.vtt` subtitle URL returned 200.
//! - Audio `www.dw.com/en/will-china-save-german-carmakers/audio-80205533`:
//!   `/graph-api/en/content/audio/80205533` returned 200 JSON with `mp3Src`, `duration: 1710`,
//!   and `posterImageUrl`; `bytes=0-1000` of the Akamai MP3 returned 200 (`audio/mpeg`, 1001 bytes).
//! - Live TV `www.dw.com/en/live-tv/channel-english`: `/graph-api/en/livestream/english` returned
//!   200 JSON with `hlsVideoSrc`; its master and `stream05/streamPlaylist.m3u8` returned `#EXTM3U`
//!   with `#EXT-X-KEY:METHOD=NONE`.
//! - Legacy/short redirect `p.dw.com/p/5QdkC` -> `av-80230988` -> `video-80230988` (301/302).

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use serde_json::Value;
use ytdlp_utils::{determine_ext, parse_duration};

pub const NAME: &str = "dw";

pub fn matches(host: &str) -> bool {
    matches!(host, "dw.com" | "www.dw.com" | "amp.dw.com" | "p.dw.com")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Content { lang: String, kind: &'static str, id: String },
    Live { lang: String, channel: String },
}

fn valid_lang(seg: &str) -> bool {
    !seg.is_empty()
        && seg.len() <= 10
        && seg.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !matches!(seg.to_ascii_lowercase().as_str(), "graph-api" | "live-tv")
}

fn digits_after<'a>(seg: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = seg.strip_prefix(prefix)?;
    (!rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())).then_some(rest)
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) || host == "p.dw.com" {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if segs.len() < 2 || !valid_lang(segs[0]) {
        return None;
    }
    let lang = segs[0].to_ascii_lowercase();
    if segs.len() == 3 && segs[1].eq_ignore_ascii_case("live-tv") {
        let ch = segs[2].strip_prefix("channel-")?;
        if !ch.is_empty() && ch.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
            return Some(Target::Live { lang, channel: ch.to_ascii_lowercase() });
        }
        return None;
    }
    let last = *segs.last()?;
    if let Some(id) = digits_after(last, "video-") {
        return Some(Target::Content { lang, kind: "video", id: id.to_string() });
    }
    if let Some(id) = digits_after(last, "audio-") {
        return Some(Target::Content { lang, kind: "audio", id: id.to_string() });
    }
    None
}

fn needs_redirect(url: &str) -> bool {
    let Ok(u) = url::Url::parse(url) else { return false };
    let Some(host) = u.host_str().map(str::to_ascii_lowercase) else { return false };
    if host == "p.dw.com" {
        return true;
    }
    let Some(last) = u.path_segments().and_then(|s| s.filter(|p| !p.is_empty()).last()) else {
        return false;
    };
    digits_after(last, "av-").is_some()
        || last.strip_prefix("e-").is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit() || b == b'-'))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let target = match target(url) {
        Some(t) => t,
        None if needs_redirect(url) => {
            let page = http.get(url, &[])?;
            if page.status >= 400 {
                return Err(format!("DW returned HTTP {} for this link", page.status));
            }
            target(&page.final_url).ok_or("Unsupported DW link: expected a video, audio, or live TV page")?
        }
        None => return Err("Unsupported DW link: expected dw.com/<lang>/.../video-<id>, audio-<id>, or live-tv/channel-<name>".into()),
    };

    match target {
        Target::Content { lang, kind, id } => {
            let api_url = format!("https://www.dw.com/graph-api/{lang}/content/{kind}/{id}");
            let data = http.get_json(&api_url, &[]).map_err(|e| format!("DW says: {e}"))?;
            from_content(&data["data"]["content"], &id, url)
        }
        Target::Live { lang, channel } => {
            let api_url = format!("https://www.dw.com/graph-api/{lang}/livestream/{channel}");
            let data = http.get_json(&api_url, &[]).map_err(|e| format!("DW says: {e}"))?;
            from_livestream(&data, &channel, url)
        }
    }
}

fn from_content(c: &Value, fallback_id: &str, url: &str) -> Result<Extracted, String> {
    if c.is_null() {
        return Err("This DW video or audio item was not found".into());
    }
    let id = c["id"].as_u64().map(|n| n.to_string()).unwrap_or_else(|| fallback_id.to_string());
    let title = c["title"]
        .as_str()
        .or_else(|| c["name"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("DW gave no title")?
        .to_string();
    let duration = c["duration"]
        .as_u64()
        .filter(|&d| d > 0)
        .or_else(|| c["durationIso8601"].as_str().and_then(parse_duration).map(|d| d as u64).filter(|&d| d > 0));
    let thumbnail = c["posterImageUrl"]
        .as_str()
        .or_else(|| c.pointer("/imageSharingMetadata/url").and_then(Value::as_str))
        .or_else(|| c.pointer("/posterImageLink/stillUrl").and_then(Value::as_str))
        .filter(|u| u.starts_with("https://"))
        .map(str::to_string);
    let uploader = c
        .pointer("/unifiedPrograms/0/name")
        .and_then(Value::as_str)
        .or_else(|| c.pointer("/authors/0/fullName").and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let webpage_url = c["canonicalUrl"].as_str().filter(|u| u.starts_with("https://")).unwrap_or(url).to_string();

    let mut formats = Vec::new();
    // Video items publish an adaptive HLS master (up to 1080p); only fall back to the single 720p
    // Open Graph MP4 when HLS is absent, since select.rs prefers sized progressive files over height=None HLS.
    if let Some(hls) = c["hlsVideoSrc"].as_str().filter(|u| u.starts_with("https://")) {
        formats.push(hls_format(hls));
    } else if let Some(mp4) = c
        .pointer("/openGraphMetadata/url")
        .and_then(Value::as_str)
        .filter(|u| u.starts_with("https://") && determine_ext(u, "") == "mp4")
    {
        let mut f = file_format("mp4", mp4, "mp4");
        f.height = c.pointer("/openGraphMetadata/height").and_then(Value::as_u64).map(|h| h as u32);
        formats.push(f);
    }
    if let Some(mp3) = c["mp3Src"].as_str().filter(|u| u.starts_with("https://")) {
        let ext = determine_ext(mp3, "mp3");
        formats.push(file_format(&ext, mp3, &ext));
    }
    if formats.is_empty() {
        return Err("This DW page has no playable video or audio stream".into());
    }

    let subtitles = c["subtitles"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let sub_url = s["subtitleUrl"].as_str().filter(|u| u.starts_with("https://"))?;
            let ext = determine_ext(sub_url, "vtt");
            let lang = s["srcLanguage"].as_str().filter(|l| !l.is_empty()).unwrap_or("und").to_string();
            let name = s["language"].as_str().filter(|n| !n.is_empty()).unwrap_or(&lang).to_string();
            Some(Subtitle { lang, name, url: sub_url.to_string(), ext, auto: false })
        })
        .collect();

    Ok(Extracted::Media(Media {
        id,
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url,
        thumbnail,
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

fn from_livestream(data: &Value, channel: &str, url: &str) -> Result<Extracted, String> {
    let channels = data.pointer("/data/livestreamChannels").and_then(Value::as_array).ok_or("DW live channel was not found")?;
    let suffix = format!("/channel-{channel}");
    let ch = channels
        .iter()
        .find(|c| c["namedUrl"].as_str().is_some_and(|u| u.ends_with(&suffix)))
        .or_else(|| channels.first())
        .ok_or("DW live channel was not found")?;
    let hls = ch["hlsVideoSrc"].as_str().filter(|u| u.starts_with("https://")).ok_or("DW live channel has no playable stream")?;
    let id = ch["id"].as_u64().map_or_else(|| channel.to_string(), |n| n.to_string());
    let title = ch["name"].as_str().map(str::trim).filter(|s| !s.is_empty()).unwrap_or("DW Live TV").to_string();
    let thumbnail = ch
        .pointer("/nextTimeSlots/0/program/posterImageUrl")
        .and_then(Value::as_str)
        .filter(|u| u.starts_with("https://"))
        .map(str::to_string);
    let webpage_url = ch["namedUrl"].as_str().filter(|p| p.starts_with('/')).map_or_else(|| url.to_string(), |p| format!("https://www.dw.com{p}"));

    Ok(Extracted::Media(Media {
        id,
        title,
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url,
        thumbnail,
        formats: vec![hls_format(hls)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{from_content, from_livestream, matches, needs_redirect, target, Target};
    use crate::model::{Extracted, Protocol};
    use serde_json::json;

    #[test]
    fn hosts() {
        assert!(matches("dw.com"));
        assert!(matches("www.dw.com"));
        assert!(matches("amp.dw.com"));
        assert!(matches("p.dw.com"));
        assert!(!matches("corporate.dw.com"));
        assert!(!matches("example.com"));
    }

    #[test]
    fn targets() {
        assert_eq!(
            target("https://www.dw.com/en/us-and-india-strike-enormous-trade-deal/video-80230988"),
            Some(Target::Content { lang: "en".into(), kind: "video", id: "80230988".into() })
        );
        assert_eq!(
            target("https://dw.com/de/thema/video-80202841"),
            Some(Target::Content { lang: "de".into(), kind: "video", id: "80202841".into() })
        );
        assert_eq!(
            target("https://www.dw.com/pt-br/will-china-save-german-carmakers/audio-80205533"),
            Some(Target::Content { lang: "pt-br".into(), kind: "audio", id: "80205533".into() })
        );
        assert_eq!(
            target("https://amp.dw.com/en/us-and-india-strike-enormous-trade-deal/video-80230988"),
            Some(Target::Content { lang: "en".into(), kind: "video", id: "80230988".into() })
        );
        assert_eq!(
            target("https://www.dw.com/en/live-tv/channel-english"),
            Some(Target::Live { lang: "en".into(), channel: "english".into() })
        );
        assert_eq!(
            target("https://www.dw.com/ar/live-tv/channel-arabic"),
            Some(Target::Live { lang: "ar".into(), channel: "arabic".into() })
        );
        assert_eq!(target("https://www.dw.com/en/top-stories/s-9097"), None);
        assert_eq!(target("https://www.dw.com/en/legal-notice/a-63500643"), None);
        assert_eq!(target("https://www.dw.com/en/slug/video-abc"), None);
        assert_eq!(target("https://p.dw.com/p/5QdkC"), None);
    }

    #[test]
    fn redirects() {
        assert!(needs_redirect("https://p.dw.com/p/5QdkC"));
        assert!(needs_redirect("https://www.dw.com/en/us-and-india-strike-enormous-trade-deal/av-80230988"));
        assert!(needs_redirect("https://www.dw.com/en/doc/e-19220158-9798"));
        assert!(!needs_redirect("https://www.dw.com/en/top-stories/s-9097"));
    }

    #[test]
    fn video_with_hls_and_subtitles() {
        let c = json!({
            "id": 80144664,
            "title": "University graduates struggle to find jobs across Europe ",
            "canonicalUrl": "https://www.dw.com/en/university-graduates-struggle-to-find-jobs-across-europe/video-80144664",
            "duration": 486,
            "posterImageUrl": "https://static.dw.com/image/80189604_605.webp",
            "hlsVideoSrc": "https://hlsvod.dw.com/i/dwtv_video/flv/ej/ej261210_,AVC_480x270,AVC_1920x1080,.mp4.csmil/master.m3u8",
            "openGraphMetadata": {
                "url": "https://tvdownloaddw-a.akamaihd.net/dwtv_video/flv/ej/ej261210_AVC_1280x720.mp4",
                "width": 1280,
                "height": 720
            },
            "subtitles": [{
                "language": "ENGLISH",
                "srcLanguage": "en",
                "subtitleUrl": "https://static.dw.com/binaries/subtitles/hash/file.vtt"
            }]
        });
        let Extracted::Media(m) = from_content(&c, "80144664", "https://www.dw.com/en/x/video-80144664").unwrap() else {
            panic!("expected media");
        };
        assert_eq!(m.id, "80144664");
        assert_eq!(m.title, "University graduates struggle to find jobs across Europe");
        assert_eq!(m.duration, Some(486));
        assert_eq!(m.thumbnail.as_deref(), Some("https://static.dw.com/image/80189604_605.webp"));
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert_eq!(m.subtitles.len(), 1);
        assert_eq!(m.subtitles[0].lang, "en");
        assert_eq!(m.subtitles[0].ext, "vtt");
    }

    #[test]
    fn video_mp4_fallback_when_hls_absent() {
        let c = json!({
            "id": 123,
            "title": "Fallback clip",
            "durationIso8601": "PT27S",
            "openGraphMetadata": {
                "url": "https://tvdownloaddw-a.akamaihd.net/clip_1280x720.mp4",
                "height": 720
            }
        });
        let Extracted::Media(m) = from_content(&c, "123", "https://www.dw.com/en/x/video-123").unwrap() else {
            panic!("expected media");
        };
        assert_eq!(m.duration, Some(27));
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].protocol, Protocol::Https);
        assert_eq!(m.formats[0].ext, "mp4");
        assert_eq!(m.formats[0].height, Some(720));
    }

    #[test]
    fn audio_mp3_item() {
        let c = json!({
            "id": 80205533,
            "title": "WIll China save German carmakers?",
            "canonicalUrl": "https://www.dw.com/en/will-china-save-german-carmakers/audio-80205533",
            "duration": 1710,
            "posterImageUrl": "https://static.dw.com/image/74145307_605.webp",
            "mp3Src": "https://radiodownloaddw-a.akamaihd.net/Events/dwelle/dira/mp3/eng/5B6C3E56.mp3",
            "unifiedPrograms": [{"name": "The Dip Podcast. Money, power & consequences."}]
        });
        let Extracted::Media(m) = from_content(&c, "80205533", "https://www.dw.com/en/x/audio-80205533").unwrap() else {
            panic!("expected media");
        };
        assert_eq!(m.id, "80205533");
        assert_eq!(m.duration, Some(1710));
        assert_eq!(m.uploader.as_deref(), Some("The Dip Podcast. Money, power & consequences."));
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].ext, "mp3");
        assert_eq!(m.formats[0].vcodec, None);
        assert_eq!(m.formats[0].acodec.as_deref(), Some("mp3"));
    }

    #[test]
    fn livestream_channel() {
        let data = json!({
            "data": {
                "livestreamChannels": [{
                    "id": 35555991,
                    "name": "DW English",
                    "namedUrl": "/en/live-tv/channel-english",
                    "hlsVideoSrc": "https://dwamdstream102.akamaized.net/hls/live/2015525/dwstream102/master.m3u8",
                    "nextTimeSlots": [{"program": {"posterImageUrl": "https://static.dw.com/image/15717077_605.webp"}}]
                }]
            }
        });
        let Extracted::Media(m) = from_livestream(&data, "english", "https://www.dw.com/en/live-tv/channel-english").unwrap() else {
            panic!("expected media");
        };
        assert_eq!(m.id, "35555991");
        assert_eq!(m.title, "DW English");
        assert_eq!(m.duration, None);
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert_eq!(m.thumbnail.as_deref(), Some("https://static.dw.com/image/15717077_605.webp"));
    }

    #[test]
    fn missing_content_errors() {
        assert!(from_content(&serde_json::Value::Null, "1", "https://www.dw.com/en/x/video-1").is_err());
    }
}
