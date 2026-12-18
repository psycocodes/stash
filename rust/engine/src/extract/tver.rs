//! TVer catch-up episodes (`tver.jp/episodes/<id>`). TVer's platform API gives an anonymous session,
//! its static content JSON names the episode's STREAKS media, and STREAKS' playback API answers with
//! the HLS stream. Plays only from Japan: elsewhere STREAKS answers a geo-restriction error, which is
//! reported as such. Series, corner and landing pages, Olympic pages, live simulcasts and DRM
//! streams are not supported.
//!
//! Independent implementation; yt-dlp's `tver.py` and `streaks.py` (Unlicense) were read for the
//! endpoints and the rule that picks one of the six rotating public API keys by the month in Japan.
//! NOT verified against a live playback: from the test network (India) STREAKS answers
//! `GEO_RESTRICTED` after the session, the content JSON and the key lookup all succeeded; the
//! playback parser works from yt-dlp's code and a hand-built fixture.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Subtitle};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

pub const NAME: &str = "tver";

const REFERER: (&str, &str) = ("Referer", "https://tver.jp/");

pub fn matches(host: &str) -> bool {
    matches!(host, "tver.jp" | "www.tver.jp")
}

/// The episode id of `/episodes/<id>` (and `/episode/<id>`).
fn episode_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        ["episodes" | "episode", id, ..] if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()) => Some(id.to_string()),
        _ => None,
    }
}

/// Which of STREAKS' `key01`..`key06` is current: the month in Japan (UTC+9) mod 6, 0 → 6.
fn key_index(unix_secs: i64) -> u32 {
    let days = (unix_secs + 9 * 3600).div_euclid(86_400);
    // Civil-from-days (Howard Hinnant's algorithm), month only.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (month - 1) % 6 + 1
}

fn nonempty(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = episode_id(url).ok_or("Unsupported TVer link: only episodes (tver.jp/episodes/<id>) are supported")?;
    let h = [REFERER, ("Origin", "https://tver.jp"), ("x-tver-platform-type", "web")];

    let session = http.post("https://platform-api.tver.jp/v2/api/platform_users/browser/create", &[("Content-Type", "application/x-www-form-urlencoded")], "device_type=pc")?;
    let session: Value = serde_json::from_str(&session.body).map_err(|_| "TVer gave no anonymous session")?;
    let (uid, token) = (session["result"]["platform_uid"].as_str().unwrap_or(""), session["result"]["platform_token"].as_str().unwrap_or(""));

    // The episode call only adds series and episode titles; the content JSON below carries the rest.
    let episode = url::Url::parse_with_params(
        &format!("https://platform-api.tver.jp/service/api/v1/callEpisode/{id}"),
        &[("platform_uid", uid), ("platform_token", token), ("require_data", "mylist,later[epefy106ur],good[epefy106ur],resume[epefy106ur]")],
    )
    .ok()
    .and_then(|u| http.get_json(u.as_str(), &h).ok())
    .map(|j| j["result"]["episode"]["content"].clone())
    .unwrap_or(Value::Null);

    let version = nonempty(&episode["version"]).or_else(|| episode["version"].as_u64().map(|v| v.to_string())).unwrap_or_else(|| "5".into());
    let content = http.get_json(&format!("https://statics.tver.jp/content/episode/{id}.json?v={version}"), &[REFERER])?;
    let (project, media) = (content["streaks"]["projectID"].as_str(), content["streaks"]["videoRefID"].as_str());
    let (Some(project), Some(media)) = (project, media) else {
        return Err("TVer gave no STREAKS media for this episode (the Brightcove-only path is not supported)".into());
    };
    let info = http.get_json("https://player.tver.jp/player/streaks_info_v2.json", &[])?;
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let api_key = info[project]["api_key"][format!("key0{}", key_index(secs))]
        .as_str()
        .ok_or("TVer's player config has no API key for this episode's project")?;
    let media_ref = if media.starts_with("ref:") { media.to_string() } else { format!("ref:{media}") };
    let page = http.get(
        &format!("https://playback.api.streaks.jp/v1/projects/{project}/medias/{media_ref}"),
        &[("Accept", "application/json"), ("Origin", "https://tver.jp"), REFERER, ("X-Streaks-Api-Key", api_key)],
    )?;
    let body: Value = serde_json::from_str(&page.body).unwrap_or(Value::Null);
    if page.status >= 400 {
        return Err(playback_error(page.status, &body));
    }
    media_from(&body, &content, &episode, &id, url)
}

/// STREAKS' refusal as a message: error id 124 / `GEO_RESTRICTED` is the Japan-only lock.
fn playback_error(status: u16, body: &Value) -> String {
    let code = body["code"].as_str().unwrap_or("");
    if code == "GEO_RESTRICTED" || body["id"] == 124 || body["id"] == 163 {
        return "TVer only plays in Japan; this connection is outside it".into();
    }
    if code == "MEDIA_NOT_FOUND" {
        return "TVer says this episode is no longer available".into();
    }
    format!("STREAKS refused the TVer playback request (HTTP {status}{}{})", if code.is_empty() { "" } else { ": " }, code)
}

fn media_from(play: &Value, content: &Value, episode: &Value, id: &str, url: &str) -> Result<Extracted, String> {
    if matches!(play["type"].as_str(), Some("live" | "linear")) {
        return Err("Live TVer streams are not supported".into());
    }
    let mut drm = false;
    let mut formats = Vec::new();
    for s in play["sources"].as_array().into_iter().flatten() {
        let Some(src) = s["src"].as_str().filter(|u| u.starts_with("https://")) else { continue };
        if s["key_systems"].as_object().is_some_and(|k| !k.is_empty()) {
            drm = true;
        } else if matches!(s["type"].as_str(), Some("application/x-mpegURL" | "application/vnd.apple.mpegurl")) && !formats.iter().any(|f: &crate::model::Format| f.url == src) {
            formats.push(hls_format(src));
        }
    }
    if formats.is_empty() {
        return Err(if drm { "This TVer episode is DRM-protected" } else { "TVer gave no HLS stream for this episode" }.into());
    }
    let subtitles = play["tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| matches!(t["kind"].as_str(), Some("captions" | "subtitles")))
        .filter_map(|t| {
            let lang = nonempty(&t["srclang"]).map_or("ja".into(), |l| l.to_lowercase());
            Some(Subtitle { name: t["label"].as_str().unwrap_or(&lang).into(), lang, url: t["src"].as_str().filter(|u| u.starts_with("https://"))?.into(), ext: "vtt".into(), auto: false })
        })
        .collect();
    let series = nonempty(&episode["seriesTitle"]);
    let title = match (&series, nonempty(&episode["title"])) {
        (Some(s), Some(e)) => format!("{s} {e}"),
        (s, e) => s.clone().or(e).or_else(|| nonempty(&content["title"])).or_else(|| nonempty(&play["name"])).unwrap_or_else(|| id.into()),
    };
    let thumb = format!("https://statics.tver.jp/images/content/thumbnail/episode/xlarge/{id}.jpg");
    Ok(Extracted::Media(Media {
        id: id.into(),
        title,
        uploader: nonempty(&episode["productionProviderName"]).or_else(|| nonempty(&content["productionProviderLabel"])),
        duration: play["duration"].as_f64().map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: Some(nonempty(&play["thumbnail"]["src"]).or_else(|| nonempty(&play["poster"]["src"])).unwrap_or(thumb)),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;
    use serde_json::json;

    #[test]
    fn ids() {
        assert!(matches("tver.jp") && !matches("tver.example.jp"));
        assert_eq!(episode_id("https://tver.jp/episodes/epc1hdugbk").as_deref(), Some("epc1hdugbk"));
        assert_eq!(episode_id("https://tver.jp/episodes/epc1hdugbk?x=1").as_deref(), Some("epc1hdugbk"));
        assert_eq!(episode_id("https://tver.jp/series/sru35hwdd2"), None);
        assert_eq!(episode_id("https://tver.jp/episodes/"), None);
    }

    #[test]
    fn key_follows_japan_month() {
        assert_eq!(key_index(1_797_400_000), 6); // 2026-12-16 → December → 12 % 6 = 0 → 6
        assert_eq!(key_index(1_767_225_600), 1); // 2026-01-01T00:00Z → January
        assert_eq!(key_index(1_780_268_400), 6); // 2026-05-31T23:00Z is already June 1st in JST
        assert_eq!(key_index(1_782_864_000), 1); // 2026-07-01T00:00Z → July → 1
    }

    /// Hand-built after yt-dlp's `streaks.py` (the real answer is Japan-only and was not captured).
    fn play() -> Value {
        json!({"id": "47da2794", "type": "file", "name": "ep.mp4", "duration": 1158.024,
            "sources": [{"id": "s1", "src": "https://tver-ntv.streaks.example/ep/playlist.m3u8", "type": "application/x-mpegURL"},
                        {"id": "s2", "src": "https://tver-ntv.streaks.example/drm/playlist.m3u8", "type": "application/x-mpegURL", "key_systems": {"com.widevine.alpha": {}}}],
            "tracks": [{"kind": "captions", "srclang": "JA", "label": "Japanese", "src": "https://tver-ntv.streaks.example/ep/ja.vtt"}, {"kind": "metadata", "src": "https://x/y"}],
            "thumbnail": {"src": "https://tver-ntv.streaks.example/ep/thumb.jpg"}})
    }

    #[test]
    fn playback_to_media() {
        let episode = json!({"title": "#2 壮烈！車大騎馬戦", "seriesTitle": "神回だけ見せます！", "productionProviderName": "日テレ"});
        let Extracted::Media(m) = media_from(&play(), &json!({}), &episode, "epc1hdugbk", "u").unwrap() else { panic!() };
        assert_eq!(m.title, "神回だけ見せます！ #2 壮烈！車大騎馬戦");
        assert_eq!((m.uploader.as_deref(), m.duration), (Some("日テレ"), Some(1158)));
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert!(!m.formats[0].url.contains("drm"));
        assert_eq!((m.subtitles.len(), m.subtitles[0].lang.as_str()), (1, "ja"));
        assert_eq!(m.thumbnail.as_deref(), Some("https://tver-ntv.streaks.example/ep/thumb.jpg"));
    }

    #[test]
    fn refusals() {
        let geo = json!({"id": 163, "code": "GEO_RESTRICTED", "status": 403, "reason": "COUNTRY_NOT_ALLOWED"});
        assert!(playback_error(403, &geo).contains("only plays in Japan"));
        assert!(playback_error(404, &json!({"code": "MEDIA_NOT_FOUND"})).contains("no longer"));
        assert!(playback_error(500, &Value::Null).contains("HTTP 500"));
        let mut drm = play();
        drm["sources"] = json!([{"src": "https://x/d.m3u8", "type": "application/x-mpegURL", "key_systems": {"a": {}}}]);
        assert!(media_from(&drm, &json!({}), &Value::Null, "i", "u").unwrap_err().contains("DRM"));
        assert!(media_from(&json!({"type": "live", "sources": []}), &json!({}), &Value::Null, "i", "u").unwrap_err().contains("Live"));
    }
}
