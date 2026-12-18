//! ARTE videos (`arte.tv/<lang>/videos/<id>/<slug>/`, `api.arte.tv/api/player/v2/config/<lang>/<id>`
//! and the embed player `arte.tv/player/v5/index.php?json_url=…`). The public player config gives the
//! title, duration, thumbnail and the HLS stream. The config is read in the page's language. For French
//! and German pages the master marks that language's voice as the default audio, which is the audio the
//! engine takes. Other editions (en, es, it, pl) get the original voice (German for the videos checked),
//! and no subtitles, since the engine does not attach HLS subtitle groups. Other versions sit in the same
//! master as audio renditions the engine does not select, so only one stream is offered. Collections
//! (RC-… ids) and the LIVE channel are not supported.
//!
//! ARTE's own refusals are returned as they are: an expired or unavailable video (`error`), a region
//! restriction (`restriction.geoblocking`) and missing rights. Nothing is worked around, and the 18+
//! header yt-dlp sends is not sent.
//!
//! Independent implementation; yt-dlp's `arte.py` (Unlicense) was read for the config endpoint, the
//! stream fields and the error fields. Verified live on 2026-12-15: `config/fr/110201-001-A` answered
//! with one HLS stream (first version `VF-STF`, protocol `API_HLS_NG_MA`), rights `{begin, end}` set and
//! `restriction.geoblocking` with `restrictedArea: false`; its master answered 200 with H.264 and H.265
//! variants up to 1920x1080 and français as the default audio. `config/de/110201-001-A`'s master defaults
//! to Deutsch. `config/en/110201-001-A` answered with one stream whose default audio is German (the
//! original; first version `VOA-STE[ANG]`). `config/fr/116126-000-A` and `config/en/116126-000-A` answered
//! `ERROR_NO_RIGHTS` with ARTE's own text. No segment was downloaded. UNVERIFIED: the region-restriction
//! payload (not seen live), live streams, the embed player (only its parsing is tested) and subtitles
//! (not offered).

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "arte";

/// Page links, with the language optional (French when absent): `/<lang>/videos/<id>/…`.
static PAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:/(fr|de|en|es|it|pl))?/videos/(\d{6}-\d{3}-[A-Z])(?:/|$)").unwrap());
static CONFIG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/api/player/v\d+/config/(fr|de|en|es|it|pl)/(\d{6}-\d{3}-[A-Z])/?$").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "arte.tv" | "www.arte.tv" | "api.arte.tv")
}

/// The (language, id) a link names: a page, a player config, or an embed whose `json_url` is one.
fn target(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    if u.path().starts_with("/player/") {
        // Only the language and id of `json_url` are used; the config is always fetched from api.arte.tv.
        let json = u.query_pairs().find(|(k, _)| k == "json_url")?.1.into_owned();
        return config_target(&json);
    }
    if let Some(c) = PAGE.captures(u.path()) {
        return Some((c.get(1).map_or("fr", |m| m.as_str()).to_string(), c[2].to_string()));
    }
    config_target(url)
}

fn config_target(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    let c = CONFIG.captures(u.path())?;
    Some((c[1].to_string(), c[2].to_string()))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    if url.contains("/RC-") {
        return Err("ARTE collections (RC-…) are not supported yet".into());
    }
    let (lang, id) = target(url).ok_or("Unsupported ARTE link: expected a video (arte.tv/<lang>/videos/<id>/<slug>/)")?;
    let cfg = http
        .get_json(&format!("https://api.arte.tv/api/player/v2/config/{lang}/{id}"), &[])
        .map_err(|e| format!("This ARTE video could not be loaded: {e}"))?;
    from_config(&cfg, &lang, url)
}

/// Builds the media from one page-language player config. Pure, so the tests use live-shaped fixtures.
fn from_config(cfg: &Value, lang: &str, url: &str) -> Result<Extracted, String> {
    let a = &cfg["data"]["attributes"];
    if !a["error"].is_null() {
        let e = &a["error"];
        let mut msg = e["title"].as_str().unwrap_or("ARTE refused this video").to_string();
        if let Some(m) = e["message"].as_str().filter(|m| !m.is_empty()) {
            msg = format!("{msg} {m}");
        }
        return Err(format!("ARTE: {msg} ({})", e["code"].as_str().unwrap_or("no code")));
    }
    let geo = &a["restriction"]["geoblocking"];
    if geo["restrictedArea"].as_bool() == Some(true) {
        return Err(format!("ARTE restricts this video to the {} area; it is not available here", geo["code"].as_str().unwrap_or("local")));
    }
    if a["rights"].is_null() {
        return Err("This ARTE video is not available in this language edition, or its broadcast rights have expired".into());
    }
    let streams = a["streams"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let format = stream_format(streams, lang).ok_or("This ARTE video has no playable stream")?;

    let m = &cfg["data"]["attributes"]["metadata"];
    let id = m["providerId"].as_str().ok_or("ARTE gave no video id")?;
    let title = m["title"].as_str().ok_or("ARTE gave no title")?;
    let title = match m["subtitle"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
        Some(sub) => format!("{title} - {sub}"),
        None => title.to_string(),
    };
    Ok(Extracted::Media(Media {
        id: id.to_string(),
        title,
        uploader: None,
        duration: m["duration"]["seconds"].as_u64().filter(|&s| s > 0),
        extractor: NAME.into(),
        webpage_url: m["link"]["url"].as_str().unwrap_or(url).to_string(),
        thumbnail: m["images"][0]["url"].as_str().map(str::to_string),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

/// The one HLS stream to offer, for the version that best matches the page language. A version ranks
/// by: the page language's own voice, then not audio description, then an original version (`VO…`).
/// Ties keep the first stream listed. The engine ranks muxed HLS by height and ignores `preferred`,
/// so a second stream of the same height could win by accident; that is why only one is offered.
fn stream_format(streams: &[Value], lang: &str) -> Option<Format> {
    let rank = |v: &Value| {
        let ad = v["audioDescription"].as_bool() == Some(true);
        (v["audioLanguage"].as_str() == Some(lang) && !ad, !ad, v["code"].as_str().is_some_and(|c| c.starts_with("VO")))
    };
    let mut candidates: Vec<((bool, bool, bool), &str, &Value)> = Vec::new();
    for s in streams.iter().filter(|s| s["protocol"].as_str().is_some_and(|p| p.contains("HLS"))) {
        let (Some(url), Some(versions)) = (s["url"].as_str().filter(|u| !u.is_empty()), s["versions"].as_array()) else { continue };
        let Some(best) = versions.iter().map(rank).max() else { continue };
        if let Some(v) = versions.iter().find(|v| rank(*v) == best) {
            candidates.push((best, url, v));
        }
    }
    let top = candidates.iter().map(|c| c.0).max()?;
    let (_, url, v) = candidates.into_iter().find(|c| c.0 == top)?;
    let mut f = hls_format(url);
    f.id = format!("hls-{}", code_id(v["code"].as_str().unwrap_or("default")));
    f.language = v["audioLanguage"].as_str().map(str::to_string);
    Some(f)
}

/// A version code such as `VOA-STE[ANG]` as a format id: letters, digits and dashes only.
fn code_id(code: &str) -> String {
    code.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect::<String>().trim_matches('_').to_string()
}

#[cfg(test)]
mod tests {
    use super::{from_config, target};
    use crate::model::Extracted;
    use serde_json::{json, Value};

    const URL: &str = "https://www.arte.tv/fr/videos/110201-001-A/berlin-bad-trip-1-6/";
    const HLS: &str = "https://manifest-arte.akamaized.net/api/manifest/v1/Generate/60dca4c7-b287-4778-a747-93a850551ae1/fr/XQ+KS+CHEV1/110201-001-A.m3u8";

    #[test]
    fn page_embed_and_config_links() {
        let id = "110201-001-A";
        assert_eq!(target(URL), Some(("fr".into(), id.into())));
        assert_eq!(target("https://www.arte.tv/videos/110201-001-A/berlin/"), Some(("fr".into(), id.into())));
        assert_eq!(target("https://www.arte.tv/de/videos/110203-006-A/zaz/"), Some(("de".into(), "110203-006-A".into())));
        assert_eq!(target("https://api.arte.tv/api/player/v2/config/en/110201-001-A"), Some(("en".into(), id.into())));
        // The yt-dlp embed example: the encoded json_url and a trailing parameter that must not matter.
        let embed = "https://www.arte.tv/player/v5/index.php?json_url=https%3A%2F%2Fapi.arte.tv%2Fapi%2Fplayer%2Fv2%2Fconfig%2Fde%2F100605-013-A&lang=de&autoplay=true&mute=0100605-013-A";
        assert_eq!(target(embed), Some(("de".into(), "100605-013-A".into())));
        assert_eq!(target("https://www.arte.tv/player/v5/index.php?json_url=https://api.arte.tv/api/player/v2/config/fr/110201-001-A"), Some(("fr".into(), id.into())));
        assert_eq!(target("https://www.arte.tv/fr/videos/RC-014000/"), None);
        assert_eq!(target("https://www.arte.tv/xx/videos/110201-001-A/"), None);
        assert_eq!(target("https://www.arte.tv/fr/videos/abc/"), None);
    }

    /// The live `config/fr/110201-001-A` answer, trimmed to the fields the module reads.
    fn live_fr(streams: Value) -> Value {
        json!({"data": {"attributes": {
            "rights": {"begin": "2026-11-30T04:00:00+00:00", "end": "2027-01-31T04:00:00+00:00"},
            "error": null,
            "restriction": {"geoblocking": {"code": "ALL", "restrictedArea": false}},
            "streams": streams,
            "metadata": {
                "providerId": "110201-001-A", "language": "fr", "title": "Berlin Bad Trip (1/6)", "subtitle": null,
                "images": [{"url": "https://api-cdn.arte.tv/img/v2/image/TYrJ7P8Yj2VH5hqS4tR4dn/940x530"}],
                "link": {"url": URL}, "duration": {"seconds": 2589}
            }
        }}})
    }

    fn fr_stream() -> Value {
        json!([{"protocol": "API_HLS_NG_MA", "url": HLS, "versions": [
            {"code": "VF-STF", "audioLanguage": "fr", "audioDescription": false},
            {"code": "VOA-STF", "audioLanguage": "de", "audioDescription": false},
            {"code": "VFAUD", "audioLanguage": "fr", "audioDescription": true}
        ]}])
    }

    #[test]
    fn live_video_gives_its_french_version() {
        let Extracted::Media(m) = from_config(&live_fr(fr_stream()), "fr", URL).unwrap() else { panic!("expected media") };
        assert_eq!(m.id, "110201-001-A");
        assert_eq!(m.title, "Berlin Bad Trip (1/6)");
        assert_eq!(m.duration, Some(2589));
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].id, "hls-VF-STF");
        assert_eq!(m.formats[0].language.as_deref(), Some("fr"));
        assert!(m.formats[0].preferred);
        assert!(m.formats[0].url.ends_with("/fr/XQ+KS+CHEV1/110201-001-A.m3u8"));
    }

    #[test]
    fn german_page_prefers_the_german_stream() {
        let streams = json!([
            {"protocol": "API_HLS_NG_MA", "url": "https://x/fr.m3u8", "versions": [{"code": "VF-STF", "audioLanguage": "fr", "audioDescription": false}]},
            {"protocol": "API_HLS_NG_MA", "url": "https://x/de.m3u8", "versions": [
                {"code": "VOA-STA", "audioLanguage": "de", "audioDescription": false},
                {"code": "VOA-STE[ANG]", "audioLanguage": "de", "audioDescription": false}
            ]}
        ]);
        let Extracted::Media(m) = from_config(&live_fr(streams), "de", URL).unwrap() else { panic!("expected media") };
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].url, "https://x/de.m3u8");
        assert_eq!(m.formats[0].id, "hls-VOA-STA");
    }

    #[test]
    fn expired_video_returns_arte_message() {
        let cfg = json!({"data": {"attributes": {
            "error": {"code": "ERROR_NO_RIGHTS", "title": "Cette vidéo n'est plus disponible.", "message": ""},
            "rights": null, "streams": [], "metadata": {}
        }}});
        let err = from_config(&cfg, "fr", URL).unwrap_err();
        assert_eq!(err, "ARTE: Cette vidéo n'est plus disponible. (ERROR_NO_RIGHTS)");
    }

    #[test]
    fn region_restriction_and_missing_rights_fail_without_a_bypass() {
        // Synthetic: the restriction payload is not seen live (UNVERIFIED).
        let geo = json!({"data": {"attributes": {"error": null, "rights": {}, "streams": fr_stream(),
            "restriction": {"geoblocking": {"restrictedArea": true, "code": "DE_FR"}}, "metadata": {}}}});
        assert!(from_config(&geo, "fr", URL).unwrap_err().contains("DE_FR"));
        let no_rights = json!({"data": {"attributes": {"error": null, "rights": null, "streams": fr_stream(), "metadata": {}}}});
        assert!(from_config(&no_rights, "fr", URL).unwrap_err().contains("not available"));
    }
}
