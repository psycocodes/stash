//! NHK WORLD-JAPAN (`www3.nhk.or.jp/nhkworld`):
//! - On-demand videos and clips (`/<lang>/shows/<id>/`, `/<lang>/shows/video/<id>/`,
//!   `/<lang>/shows/<show>/<id>/`, and legacy `/<lang>/ondemand/video/<id>/`): metadata and
//!   HLS master URL from `api.nhkworld.jp/showsapi/v1/<lang>/video_(episodes|clips)/<id>`.
//! - On-demand audio (`/<lang>/shows/audio/<id>/` and `/<lang>/ondemand/audio/<id>/`):
//!   metadata from `showsapi/v1/<lang>/audio_episodes/<id>` and audio-only HLS (`index.m3u8`)
//!   on `vod-stream.nhk.jp`.
//! - Live TV (`/<lang>/live/` and `/<lang>/live_tv/`): HLS master from
//!   `livepl.nhkworld.jp/hlslive_web.json` (or `livepl-premium.nhkworld.jp/hlslive_premium_web.json`
//!   for `ja`), recorded from the live edge with `duration: None`. NHK World Premium (`ja`) is
//!   blocked inside Japan via `location.nhk.or.jp/geoip/area.json` (no bypass).
//!
//! Subtitles in `showsapi` are only listed as `caption_langs` and served as segmented `s1.m3u8`
//! playlists inside the HLS master, so `subtitles` is only populated if the API JSON lists
//! direct `.vtt` or `.ttml` URLs.
//!
//! Independent implementation; yt-dlp's `nhk.py` (Unlicense) was read for the `showsapi/v1`
//! endpoints, video/clip/audio ID rules, and the `vod-stream.nhk.jp` audio HLS path rule.
//! Verified live on 2026-12-15:
//! - Video episode `5102015` (`showsapi/v1/en/video_episodes/5102015` returned 200 JSON; its
//!   `masterpl.hls.nhkworld.jp/hls/w/510201520261215001/master.m3u8` returned `#EXTM3U` with
//!   variants up to 1280x720), video episode `5125014` (`caption_langs` + HLS master with
//!   `s1.m3u8` subtitle playlists), and video clip `99990ow` (`vod-stream.nhk.jp/.../index.m3u8`).
//! - Audio episode `japanese-20260112-2` (`showsapi/v1/en/audio_episodes/japanese-20260112-2`
//!   returned 200 JSON; `vod-stream.nhk.jp/.../index.m3u8` returned `#EXTM3U` with 64k AAC).
//! - Live TV config `livepl.nhkworld.jp/hlslive_web.json` (`masterpl.hls.nhkworld.jp/hls/w/live/master.m3u8`)
//!   and `livepl-premium.nhkworld.jp/hlslive_premium_web.json` (`.../hls/wp/live/master.m3u8`),
//!   both returning `#EXTM3U` 200. No media segments were downloaded; the Japan geo-restriction
//!   path (`country_code == "JP"`) was observed in NHK's live JS and `geoip/area.json` and is
//!   unverified from a Japanese IP.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use serde_json::Value;

pub const NAME: &str = "nhk";

const NHK_BASE: &str = "https://www3.nhk.or.jp/";
const VOD_STREAM_BASE: &str = "https://vod-stream.nhk.jp/";
const SHOWS_API: &str = "https://api.nhkworld.jp/showsapi/v1";
const LIVE_CONFIG: &str = "https://livepl.nhkworld.jp/hlslive_web.json";
const LIVE_PREMIUM_CONFIG: &str = "https://livepl-premium.nhkworld.jp/hlslive_premium_web.json";
const GEOIP_API: &str = "https://location.nhk.or.jp/geoip/area.json";
const LIVE_THUMB: &str = "https://www3.nhk.or.jp/nhkworld/common/assets/live/images/newlive/placeholder_img_1536x864.png";
const LIVE_PREMIUM_THUMB: &str = "https://www3.nhk.or.jp/nhkworld/common/assets/live/images/newlive/placeholder_img-premium_1536x864.png";

pub fn matches(host: &str) -> bool {
    host == "www3.nhk.or.jp"
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Video { lang: String, id: String, is_clip: bool },
    Audio { lang: String, id: String },
    Live { lang: String },
}

fn valid_lang(s: &str) -> bool {
    !s.is_empty() && s.len() <= 8 && s.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-')
}

fn is_plain_id(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Video episodes are `\d{4}[\da-z]\d+` (e.g. `5102015`, `0020271111`); clips start with `9999`
/// and may end in letters (`9999011`, `9999a07`, `99990ow`).
fn is_video_id(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 6 || !b.iter().all(u8::is_ascii_alphanumeric) {
        return false;
    }
    if s.starts_with("9999") {
        return true;
    }
    b[..4].iter().all(u8::is_ascii_digit) && b[5..].iter().all(u8::is_ascii_digit)
}

/// Audio episode ids have the form `<slug>-<YYYYMMDD>-<suffix>` (e.g. `japanese-20260112-2`).
fn is_audio_id(s: &str) -> bool {
    let Some((rest, suffix)) = s.rsplit_once('-') else { return false };
    let Some((slug, date)) = rest.rsplit_once('-') else { return false };
    !slug.is_empty()
        && slug.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        && date.len() == 8
        && date.bytes().all(|b| b.is_ascii_digit())
        && !suffix.is_empty()
        && suffix.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let ["nhkworld", lang, rest @ ..] = segs.as_slice() else {
        return None;
    };
    if !valid_lang(lang) {
        return None;
    }
    let lang = lang.to_ascii_lowercase();
    match rest {
        ["live" | "live_tv"] => Some(Target::Live { lang }),
        ["ondemand", "video", id] | ["shows", "video", id] if is_plain_id(id) => {
            let id = id.to_ascii_lowercase();
            Some(Target::Video { lang, is_clip: id.starts_with("9999"), id })
        }
        ["shows", id] | ["shows", _, id] if is_video_id(id) => {
            let id = id.to_ascii_lowercase();
            Some(Target::Video { lang, is_clip: id.starts_with("9999"), id })
        }
        ["ondemand" | "shows", "audio", id] if is_audio_id(id) => Some(Target::Audio { lang, id: id.to_string() }),
        _ => None,
    }
}

fn resolve_url(base: &str, rel_or_abs: &str) -> Option<String> {
    let s = rel_or_abs.trim();
    if s.is_empty() {
        return None;
    }
    url::Url::parse(base)
        .and_then(|b| b.join(s))
        .ok()
        .map(|u| u.to_string())
        .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
}

fn audio_hls_url(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if s.split(['?', '#']).next().is_some_and(|p| p.ends_with(".m3u8")) {
        return resolve_url(VOD_STREAM_BASE, s);
    }
    let stem = s.strip_suffix(".m4a").unwrap_or(s).trim_end_matches('/');
    resolve_url(VOD_STREAM_BASE, &format!("{stem}/index.m3u8"))
}

fn get_json(http: &Http, url: &str) -> Result<Value, String> {
    let page = http.get(url, &[])?;
    let parsed: Option<Value> = serde_json::from_str(&page.body).ok();
    if page.status >= 400 {
        let msg = parsed
            .as_ref()
            .and_then(|v| v["message"].as_str().or_else(|| v["error"].as_str()))
            .map(str::trim)
            .filter(|s| !s.is_empty());
        return Err(match (page.status, msg) {
            (404, _) => "This NHK WORLD-JAPAN item was not found or has expired".into(),
            (403, Some(m)) => format!("NHK WORLD-JAPAN refused access: {m}"),
            (403, None) => "This NHK WORLD-JAPAN item is restricted in your region or unavailable (HTTP 403)".into(),
            (s, Some(m)) => format!("NHK WORLD-JAPAN answered HTTP {s}: {m}"),
            (s, None) => format!("NHK WORLD-JAPAN answered HTTP {s}"),
        });
    }
    parsed.ok_or_else(|| "NHK WORLD-JAPAN returned invalid JSON".into())
}

fn parse_episode(ep: &Value, is_video: bool, fallback_id: &str, lang: &str, url: &str) -> Result<Media, String> {
    if ep["domestic_only"].as_bool() == Some(true) || ep["geo_blocked"].as_bool() == Some(true) {
        let reason = ep["geo_message"]
            .as_str()
            .or_else(|| ep["restriction_reason"].as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("This NHK WORLD-JAPAN item is only available in Japan");
        return Err(reason.to_string());
    }

    let stream = if is_video { &ep["video"] } else { &ep["audio"] };
    let raw_stream = stream["url"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("NHK WORLD-JAPAN has no playable stream for this item (it may have expired)")?;

    let format = if is_video {
        let hls = resolve_url(NHK_BASE, raw_stream).ok_or("NHK WORLD-JAPAN returned an invalid video stream URL")?;
        hls_format(&hls)
    } else {
        let hls = audio_hls_url(raw_stream).ok_or("NHK WORLD-JAPAN returned an invalid audio stream URL")?;
        let mut f = hls_format(&hls);
        f.vcodec = None;
        f.ext = "m4a".into();
        f.language = Some(lang.to_string());
        f
    };

    let show = ep
        .pointer("/video_program/title")
        .or_else(|| ep.pointer("/audio_program/title"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let ep_title = ep["title"].as_str().map(str::trim).filter(|s| !s.is_empty());
    let title = ep_title.or(show).ok_or("NHK WORLD-JAPAN gave no title")?.to_string();

    let ep_id = ep["id"].as_str().filter(|s| !s.is_empty()).unwrap_or(fallback_id);
    let ep_lang = ep["lang"].as_str().filter(|s| !s.is_empty()).unwrap_or(lang);
    let id = format!("{ep_id}-{ep_lang}");

    let thumbnail = ep["images"]
        .as_array()
        .and_then(|imgs| imgs.iter().max_by_key(|img| img["width"].as_u64().unwrap_or(0)))
        .and_then(|img| img["url"].as_str())
        .or_else(|| ep["sns_image"].as_str())
        .and_then(|u| resolve_url(NHK_BASE, u));

    let webpage_url = ep["url"]
        .as_str()
        .and_then(|u| resolve_url(NHK_BASE, u))
        .unwrap_or_else(|| url.to_string());

    let subtitles = ep["subtitles"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let sub_url = s["url"].as_str().and_then(|u| resolve_url(NHK_BASE, u))?;
            let path = sub_url.split(['?', '#']).next()?;
            let ext = if path.ends_with(".vtt") {
                "vtt"
            } else if path.ends_with(".ttml") || path.ends_with(".xml") {
                "ttml"
            } else {
                return None;
            };
            let sub_lang = s["lang"].as_str().or_else(|| s["language"].as_str()).unwrap_or(ep_lang);
            let name = s["name"].as_str().unwrap_or(sub_lang);
            Some(Subtitle { lang: sub_lang.into(), name: name.into(), url: sub_url, ext: ext.into(), auto: false })
        })
        .collect();

    Ok(Media {
        id,
        title,
        uploader: show.map(str::to_string),
        duration: stream["duration"].as_u64().filter(|&d| d > 0),
        extractor: NAME.into(),
        webpage_url,
        thumbnail,
        formats: vec![format],
        subtitles,
        filename: None, live: false,
    })
}

fn extract_live(http: &Http, lang: &str, url: &str) -> Result<Media, String> {
    let premium = lang == "ja";
    if premium {
        if let Ok(geo) = http.get_json(GEOIP_API, &[]) {
            if geo["country_code"].as_str() == Some("JP") {
                return Err("NHK WORLD-JAPAN Premium live TV is not available inside Japan".into());
            }
        }
    }
    let config_url = if premium { LIVE_PREMIUM_CONFIG } else { LIVE_CONFIG };
    let config = get_json(http, config_url)?;
    let key = if premium { "premium" } else { "jstrm" };
    let master = config["main"][key]
        .as_str()
        .map(str::trim)
        .filter(|u| u.starts_with("https://"))
        .ok_or("NHK WORLD-JAPAN live player config gave no HLS stream URL")?;

    let check = http.get(master, &[])?;
    if matches!(check.status, 403 | 451) {
        return Err("This NHK WORLD-JAPAN live stream is not available in your region".into());
    }
    if check.status >= 400 {
        return Err(format!("NHK WORLD-JAPAN live stream answered HTTP {}", check.status));
    }
    if !check.body.contains("#EXTM3U") {
        return Err("NHK WORLD-JAPAN live stream did not return an HLS playlist".into());
    }

    Ok(Media {
        id: if premium { "nhkworld-live-ja".into() } else { format!("nhkworld-live-{lang}") },
        title: if premium { "NHK WORLD-JAPAN Premium Live" } else { "NHK WORLD-JAPAN Live" }.into(),
        uploader: Some("NHK WORLD-JAPAN".into()),
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: Some(if premium { LIVE_PREMIUM_THUMB } else { LIVE_THUMB }.into()),
        formats: vec![hls_format(master)],
        subtitles: vec![],
        filename: None, live: true,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let target = parse_target(url).ok_or(
        "Unsupported NHK WORLD-JAPAN link: expected an on-demand video (/ondemand/video/<id> or /shows/<id>), on-demand audio (/ondemand/audio/<id> or /shows/audio/<id>), or live TV (/live/ or /live_tv/)",
    )?;

    match target {
        Target::Video { lang, id, is_clip } => {
            let endpoint = if is_clip { "video_clips" } else { "video_episodes" };
            let ep = get_json(http, &format!("{SHOWS_API}/{lang}/{endpoint}/{id}"))?;
            Ok(Extracted::Media(parse_episode(&ep, true, &id, &lang, url)?))
        }
        Target::Audio { lang, id } => {
            let ep = get_json(http, &format!("{SHOWS_API}/{lang}/audio_episodes/{id}"))?;
            Ok(Extracted::Media(parse_episode(&ep, false, &id, &lang, url)?))
        }
        Target::Live { lang } => Ok(Extracted::Media(extract_live(http, &lang, url)?)),
    }
}

#[cfg(test)]
mod tests {
    use super::{audio_hls_url, matches, parse_episode, parse_target, Target};
    use crate::model::Protocol;
    use serde_json::json;

    #[test]
    fn hosts() {
        assert!(matches("www3.nhk.or.jp"));
        assert!(!matches("nhk.or.jp"));
        assert!(!matches("example.com"));
    }

    #[test]
    fn urls() {
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/en/ondemand/video/5102015/"),
            Some(Target::Video { lang: "en".into(), id: "5102015".into(), is_clip: false })
        );
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/en/shows/5102015/"),
            Some(Target::Video { lang: "en".into(), id: "5102015".into(), is_clip: false })
        );
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/en/shows/scienceview/5102015/"),
            Some(Target::Video { lang: "en".into(), id: "5102015".into(), is_clip: false })
        );
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/en/ondemand/video/9999a07/"),
            Some(Target::Video { lang: "en".into(), id: "9999a07".into(), is_clip: true })
        );
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/en/shows/99990ow/"),
            Some(Target::Video { lang: "en".into(), id: "99990ow".into(), is_clip: true })
        );
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/en/ondemand/audio/japanese-20260112-2/"),
            Some(Target::Audio { lang: "en".into(), id: "japanese-20260112-2".into() })
        );
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/es/shows/audio/e_japanese-20230123-1/"),
            Some(Target::Audio { lang: "es".into(), id: "e_japanese-20230123-1".into() })
        );
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/en/live/"),
            Some(Target::Live { lang: "en".into() })
        );
        assert_eq!(
            parse_target("https://www3.nhk.or.jp/nhkworld/ja/live_tv/"),
            Some(Target::Live { lang: "ja".into() })
        );
        // Show / program listing pages are not single media items.
        assert_eq!(parse_target("https://www3.nhk.or.jp/nhkworld/en/shows/japanrailway/"), None);
        assert_eq!(parse_target("https://www3.nhk.or.jp/nhkworld/en/shows/10yearshayaomiyazaki/"), None);
        assert_eq!(parse_target("https://www3.nhk.or.jp/nhkworld/en/shows/audio/programs/japanese/"), None);
        assert_eq!(parse_target("https://www3.nhk.or.jp/news/"), None);
    }

    #[test]
    fn audio_hls_paths() {
        assert_eq!(
            audio_hls_url("/nhkworld/upld/medias/en/radio/program/20261215043000_english_1.m4a").as_deref(),
            Some("https://vod-stream.nhk.jp/nhkworld/upld/medias/en/radio/program/20261215043000_english_1/index.m3u8")
        );
        assert_eq!(
            audio_hls_url("https://vod-stream.nhk.jp/nhkworld/en/rod/audio/x/index.m3u8").as_deref(),
            Some("https://vod-stream.nhk.jp/nhkworld/en/rod/audio/x/index.m3u8")
        );
    }

    #[test]
    fn video_and_audio_json() {
        let ep = json!({
            "id": "5102015",
            "lang": "en",
            "title": "The Shape-Shifting Potential of Hydrogels",
            "url": "/nhkworld/en/shows/5102015/",
            "video_program": { "title": "Science View" },
            "images": [
                { "url": "/nhkworld/en/shows/5102015/images/wide_s.jpg", "width": 320 },
                { "url": "/nhkworld/en/shows/5102015/images/wide_l.jpg", "width": 1536 }
            ],
            "video": {
                "url": "https://masterpl.hls.nhkworld.jp/hls/w/510201520261215001/master.m3u8",
                "duration": 1680
            }
        });
        let m = parse_episode(&ep, true, "5102015", "en", "https://www3.nhk.or.jp/nhkworld/en/ondemand/video/5102015/").unwrap();
        assert_eq!(m.id, "5102015-en");
        assert_eq!(m.title, "The Shape-Shifting Potential of Hydrogels");
        assert_eq!(m.uploader.as_deref(), Some("Science View"));
        assert_eq!(m.duration, Some(1680));
        assert_eq!(m.thumbnail.as_deref(), Some("https://www3.nhk.or.jp/nhkworld/en/shows/5102015/images/wide_l.jpg"));
        assert_eq!(m.webpage_url, "https://www3.nhk.or.jp/nhkworld/en/shows/5102015/");
        assert_eq!(m.formats[0].protocol, Protocol::Hls);

        let audio = json!({
            "id": "japanese-20260112-2",
            "lang": "en",
            "title": "Lesson 12",
            "audio_program": { "title": "Easy Japanese" },
            "audio": {
                "url": "/nhkworld/upld/medias/en/radio/program/20261215043000_english_1.m4a",
                "duration": 599
            }
        });
        let a = parse_episode(&audio, false, "japanese-20260112-2", "en", "https://www3.nhk.or.jp/nhkworld/en/shows/audio/japanese-20260112-2/").unwrap();
        assert_eq!(a.uploader.as_deref(), Some("Easy Japanese"));
        assert_eq!(a.duration, Some(599));
        assert_eq!(a.formats[0].vcodec, None);
        assert_eq!(a.formats[0].ext, "m4a");
        assert_eq!(a.formats[0].language.as_deref(), Some("en"));
    }

    #[test]
    fn expired_or_domestic_errors() {
        let expired = json!({ "id": "1", "title": "Old", "video": { "url": null } });
        assert!(parse_episode(&expired, true, "1", "en", "https://www3.nhk.or.jp/nhkworld/en/shows/1/").is_err());

        let geo = json!({ "id": "2", "title": "JP", "domestic_only": true, "video": { "url": "https://x/m.m3u8" } });
        let err = parse_episode(&geo, true, "2", "ja", "https://www3.nhk.or.jp/nhkworld/ja/shows/2/").unwrap_err();
        assert!(err.contains("Japan"));
    }
}
