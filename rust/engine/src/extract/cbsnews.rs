//! CBS News videos (`cbsnews.com/video/<slug>/`, `/live/video/<slug>/`), news articles with one
//! embedded main video (`cbsnews.com/news/<slug>/`), and public live streams (`cbsnews.com/live/`,
//! CBS News 24/7, plus local station `/<locale>/...` equivalents).
//!
//! Video and live pages embed `CBSNEWS.defaultPayload` JSON (or `data-video-player` attributes)
//! pointing to an unencrypted HLS master (`video` / `video2`); `/live/` also falls back to the
//! public `feeds-cbsn.cbsnews.com/2.0/rundown/` endpoint. Article pages (`/news/<slug>/`) extract
//! their primary video from `CBSNEWS.defaultPayload` / `data-video-player` when present, or follow
//! `<meta name="twitter:player">` to the article's canonical `/video/<slug>/` page (ignoring the
//! site-wide `live-cbsnews` sticky player fallback on video-less articles). Captions are included
//! when a plain VTT/SRT URL is present in the data, or via WebVTT `TYPE=SUBTITLES` playlists in
//! the VOD HLS master. TV-provider/Paramount+ gates (`allAccessBlock`), DRM (`SAMPLE-AES`/key
//! formats), and geo-restricted streams fail clearly with no bypass.
//!
//! Independent implementation; yt-dlp's `cbsnews.py` (Unlicense) was read for the payload global,
//! local station edition codes, and live rundown endpoint. Verified live on 2026-12-15 from India:
//! - Video pages `www.cbsnews.com/video/nyc-subway-getting-more-dangerous-why/` and
//!   `www.cbsnews.com/video/121126-48-hours-case-by-case-episode-34/`: `CBSNEWS.defaultPayload`
//!   returned `items[0]` with `type: "vod"`, `duration`, `images.hd`, and `prod.vodvideo.cbsnews.com`
//!   `master.m3u8` (up to 1080p); `captions` in the JSON was `.adb_xml` (skipped), while the HLS
//!   master listed `subs_en.m3u8` serving `vtt_chunks_en/sub0.vtt` etc.
//! - Article pages `www.cbsnews.com/news/nvidia-ai-chips-china-military/`,
//!   `www.cbsnews.com/news/9-takeaways-anthropic-ceo-dario-amodeis-60-minutes-interview/`, and
//!   `www.cbsnews.com/newyork/news/citi-bike-capped-rides-fees-membership-nyc-zohran-mamdani/`:
//!   `twitter:player` pointed to the primary `/video/<slug>/` page (which served
//!   `CBSNEWS.defaultPayload`), and `og:video:url` carried the same `master.m3u8`.
//! - Live stream `www.cbsnews.com/live/` (and `www.cbsnews.com/newyork/live/`):
//!   `CBSNEWS.defaultPayload` returned `type: "live"`, `duration: -1`, `dai.google.com/.../master.m3u8`
//!   (`video`), and `airspace-cdn.cbsivideo.com/index.m3u8` (`video2`), both plain unencrypted HLS
//!   up to 1080p; `feeds-cbsn.cbsnews.com/2.0/rundown/?partner=cbsnsite&edition=CBSN-US&type=live`
//!   also returned 200 JSON with `videoUrlDAI` and `videoUrl.base`.
//! - Unverified: live TV-provider/Paramount+ gated items, DRM-protected streams, geo-blocked
//!   error payloads, and plain `.vtt`/`.srt` URLs in `item.captions`.

use super::{file_format, hls_format};
use crate::hls;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;
use ytdlp_utils::{determine_ext, parse_duration, unescape_html};

pub const NAME: &str = "cbsnews";

const RUNDOWN_API: &str = "https://feeds-cbsn.cbsnews.com/2.0/rundown/";

static DEFAULT_PAYLOAD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"CBSNEWS\.defaultPayload\s*=\s*").unwrap());
static DATA_VIDEO_PLAYER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\bdata-video-player\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());
static GEO_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:this (?:video|stream|content) is )?(?:not available|unavailable) in your (?:country|region|area|location)|only available in (?:the )?(?:united states|u\.s\.)")
        .unwrap()
});
static AUTH_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:sign in with your tv provider|tv provider login|requires? (?:a )?(?:paramount\+|cbs all access|tv[- ]provider) (?:subscription|sign[- ]?in))")
        .unwrap()
});

pub fn matches(host: &str) -> bool {
    matches!(host, "cbsnews.com" | "www.cbsnews.com")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Video { locale: Option<String>, slug: String },
    Article { locale: Option<String>, slug: String },
    Live { locale: Option<String> },
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn valid_locale(s: &str) -> bool {
    !s.is_empty()
        && s.bytes().all(|b| b.is_ascii_alphabetic())
        && !matches!(
            s.to_ascii_lowercase().as_str(),
            "video" | "news" | "live" | "embed" | "xhr" | "show" | "shows" | "tag" | "topic"
        )
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        ["live"] => Some(Target::Live { locale: None }),
        [loc, "live"] if valid_locale(loc) => Some(Target::Live { locale: Some(loc.to_ascii_lowercase()) }),
        ["video", slug] | ["live", "video", slug] if valid_slug(slug) && !slug.eq_ignore_ascii_case("xhr") => {
            Some(Target::Video { locale: None, slug: slug.to_string() })
        }
        [loc, "video", slug] | [loc, "live", "video", slug]
            if valid_locale(loc) && valid_slug(slug) && !slug.eq_ignore_ascii_case("xhr") =>
        {
            Some(Target::Video { locale: Some(loc.to_ascii_lowercase()), slug: slug.to_string() })
        }
        ["news", slug] if valid_slug(slug) => Some(Target::Article { locale: None, slug: slug.to_string() }),
        [loc, "news", slug] if valid_locale(loc) && valid_slug(slug) => {
            Some(Target::Article { locale: Some(loc.to_ascii_lowercase()), slug: slug.to_string() })
        }
        _ => None,
    }
}

fn edition_for_locale(locale: Option<&str>) -> Option<&'static str> {
    match locale {
        None => Some("CBSN-US"),
        Some("baltimore") => Some("CBSN-BAL"),
        Some("boston") => Some("CBSN-BOS"),
        Some("chicago") => Some("CBSN-CHI"),
        Some("colorado") => Some("CBSN-DEN"),
        Some("detroit") => Some("CBSN-DET"),
        Some("losangeles") => Some("CBSN-LA"),
        Some("miami") => Some("CBSN-MIA"),
        Some("minnesota") => Some("CBSN-MIN"),
        Some("newyork") => Some("CBSN-NY"),
        Some("philadelphia") => Some("CBSN-PHI"),
        Some("pittsburgh") => Some("CBSN-PIT"),
        Some("sacramento") => Some("CBSN-SAC"),
        Some("sanfrancisco") => Some("CBSN-SF"),
        Some("texas") => Some("CBSN-DAL"),
        Some(_) => None,
    }
}

fn meta(html: &str, key: &str) -> Option<String> {
    let k = regex::escape(key);
    let a = Regex::new(&format!(r#"(?is)<meta[^>]+(?:property|name)\s*=\s*["']{k}["'][^>]*content\s*=\s*["']([^"']+)"#)).unwrap();
    let b = Regex::new(&format!(r#"(?is)<meta[^>]+content\s*=\s*["']([^"']+)["'][^>]*(?:property|name)\s*=\s*["']{k}["']"#)).unwrap();
    a.captures(html)
        .or_else(|| b.captures(html))
        .map(|c| unescape_html(&c[1]).trim().to_string())
        .filter(|s| !s.is_empty())
}

fn default_payload_item(html: &str) -> Option<Value> {
    let m = DEFAULT_PAYLOAD.find(html)?;
    let rest = html[m.end()..].trim_start();
    if !rest.starts_with('{') {
        return None;
    }
    let v = serde_json::Deserializer::from_str(rest).into_iter::<Value>().next()?.ok()?;
    v.pointer("/items/0").filter(|it| it.is_object()).cloned()
}

fn data_video_player_item(html: &str) -> Option<Value> {
    let c = DATA_VIDEO_PLAYER.captures(html)?;
    let raw = c.get(1).or_else(|| c.get(2))?.as_str();
    let decoded = unescape_html(raw);
    let v: Value = serde_json::from_str(decoded.trim()).ok()?;
    if v.get("items").is_some() {
        v.pointer("/items/0").filter(|it| it.is_object()).cloned()
    } else if v.is_object() {
        Some(v)
    } else {
        None
    }
}

fn http_url(v: &Value) -> Option<String> {
    v.as_str()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .map(str::to_string)
}

fn stream_url(item: &Value) -> Option<String> {
    [
        item.get("video"),
        item.get("video2"),
        item.get("videoUrlDAI"),
        item.pointer("/videoUrl/base"),
        item.get("videoUrl"),
        item.get("hls"),
        item.get("src"),
    ]
    .into_iter()
    .flatten()
    .find_map(http_url)
    .or_else(|| {
        item.get("url")
            .and_then(http_url)
            .filter(|u| matches!(determine_ext(u, "").to_ascii_lowercase().as_str(), "m3u8" | "mp4"))
    })
}

fn parse_item_duration(v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n
            .as_u64()
            .filter(|&d| d > 0)
            .or_else(|| n.as_f64().filter(|&d| d > 0.0).map(|d| d.round() as u64)),
        Value::String(s) => parse_duration(s.trim()).filter(|&d| d > 0.0).map(|d| d.round() as u64),
        _ => None,
    }
}

fn is_truthy_flag(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::String(s) => !s.trim().is_empty() && !s.eq_ignore_ascii_case("false"),
        Value::Object(o) => !o.is_empty(),
        Value::Number(n) => n.as_i64().is_some_and(|x| x != 0),
        _ => false,
    }
}

fn geo_message(item: &Value, html: &str) -> Option<String> {
    let geo = item.get("geo");
    if let Some(msg) = geo.and_then(|g| g["message"].as_str()).map(str::trim).filter(|s| !s.is_empty()) {
        return Some(format!("CBS News says: {msg}"));
    }
    if let Some(countries) = geo.and_then(|g| g["countries"].as_array()) {
        let codes: Vec<&str> = countries.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()).collect();
        if !codes.is_empty() {
            let blacklist = geo.and_then(|g| g["blacklist"].as_bool()).unwrap_or(false);
            return Some(if blacklist {
                "This CBS News stream is geo-restricted and not available in your region".into()
            } else {
                format!("This CBS News stream is geo-restricted (only available in {})", codes.join(", "))
            });
        }
    }
    if geo.and_then(|g| g["blocked"].as_bool()) == Some(true) {
        return Some("This CBS News stream is geo-restricted and not available in your region".into());
    }
    GEO_TEXT.find(html).map(|m| format!("CBS News says: {}", m.as_str().trim()))
}

fn check_access_flags(item: &Value, html: &str) -> Result<(), String> {
    if is_truthy_flag(&item["allAccessBlock"])
        || item["requiresAuth"].as_bool() == Some(true)
        || item["authRequired"].as_bool() == Some(true)
        || item["mvpdRequired"].as_bool() == Some(true)
        || item["isPaid"].as_bool() == Some(true)
    {
        return Err("This CBS News video requires a TV-provider sign-in or subscription, which is not supported".into());
    }
    let drm_fmt = item["format"].as_str().is_some_and(|f| {
        let low = f.to_ascii_lowercase();
        low.contains("drm") || low.contains("widevine") || low.contains("fairplay") || low.contains("playready")
    });
    if is_truthy_flag(&item["drm"]) || item["isDrm"].as_bool() == Some(true) || drm_fmt {
        return Err("This CBS News video is DRM-protected, which is not supported".into());
    }
    if stream_url(item).is_none() {
        if let Some(geo) = geo_message(item, html) {
            return Err(geo);
        }
        if AUTH_TEXT.is_match(html) {
            return Err("This CBS News video requires a TV-provider sign-in or subscription, which is not supported".into());
        }
    }
    Ok(())
}

fn has_drm_tag(playlist: &str) -> bool {
    for line in playlist.lines().map(str::trim) {
        if !line.starts_with("#EXT-X-KEY:") && !line.starts_with("#EXT-X-SESSION-KEY:") {
            continue;
        }
        let upper = line.to_ascii_uppercase();
        if upper.contains("METHOD=SAMPLE-AES")
            || upper.contains("COM.APPLE.STREAMINGKEYDELIVERY")
            || upper.contains("EDEF8BA9-79D6-4ACE-A3C8-27DCD51D21ED")
            || upper.contains("WIDEVINE")
            || upper.contains("PLAYREADY")
            || (line.starts_with("#EXT-X-SESSION-KEY:") && !upper.contains("METHOD=NONE") && !upper.contains("METHOD=AES-128"))
        {
            return true;
        }
    }
    false
}

fn plain_caption(url: &str, lang: &str, name: &str) -> Option<Subtitle> {
    let ext = determine_ext(url, "").to_ascii_lowercase();
    matches!(ext.as_str(), "vtt" | "srt").then(|| Subtitle {
        lang: lang.to_string(),
        name: name.to_string(),
        url: url.to_string(),
        ext,
        auto: false,
    })
}

fn json_subtitles(item: &Value) -> Vec<Subtitle> {
    let mut out = Vec::new();
    let mut push_from = |v: &Value| match v {
        Value::String(s) => {
            if let Some(u) = http_url(&Value::String(s.clone())) {
                if let Some(sub) = plain_caption(&u, "en", "English") {
                    if out.iter().all(|x: &Subtitle| x.url != sub.url) {
                        out.push(sub);
                    }
                }
            }
        }
        Value::Array(arr) => {
            for entry in arr {
                let Some(u) = entry.get("url").or_else(|| entry.get("src")).and_then(http_url) else {
                    continue;
                };
                let lang = entry
                    .get("lang")
                    .or_else(|| entry.get("language"))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("en");
                let name = entry
                    .get("name")
                    .or_else(|| entry.get("label"))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(lang);
                if let Some(sub) = plain_caption(&u, lang, name) {
                    if out.iter().all(|x: &Subtitle| x.url != sub.url) {
                        out.push(sub);
                    }
                }
            }
        }
        _ => {}
    };
    push_from(&item["captions"]);
    push_from(&item["subtitles"]);
    out
}

fn hls_webvtt_subtitles(http: &Http, master_body: &str, master_url: &str) -> Vec<Subtitle> {
    hls::subtitle_renditions(master_body, master_url)
        .into_iter()
        .filter_map(|(lang, name, sub_url)| {
            let page = http.get_cached(&sub_url, &[]).ok()?;
            (page.status < 400 && page.body.contains(".vtt")).then_some(Subtitle {
                lang,
                name,
                url: sub_url,
                ext: "vtt".into(),
                auto: false,
            })
        })
        .collect()
}

fn check_hls_master(http: &Http, hls_url: &str, item: &Value, html: &str) -> Result<(String, String), String> {
    let master = http.get(hls_url, &[]).map_err(|e| format!("CBS News stream could not be loaded: {e}"))?;
    match master.status {
        200..=299 => {}
        451 => {
            return Err(geo_message(item, html)
                .unwrap_or_else(|| "This CBS News stream is geo-restricted and not available in your region".into()));
        }
        401 | 403 => {
            if let Some(geo) = geo_message(item, html) {
                return Err(geo);
            }
            return Err("CBS News refused access to this stream (HTTP 403; it may be geo-restricted or require TV-provider sign-in)".into());
        }
        s => return Err(format!("CBS News stream returned HTTP {s}")),
    }
    if !master.body.trim_start().starts_with("#EXTM3U") {
        return Err("CBS News did not return a valid HLS playlist".into());
    }
    if has_drm_tag(&master.body) {
        return Err("This CBS News stream uses DRM, which is not supported".into());
    }
    Ok((master.body, master.final_url))
}

fn build_media(
    http: Option<&Http>,
    item: &Value,
    html: &str,
    webpage_url: &str,
    fallback_id: &str,
    force_live: bool,
) -> Result<Extracted, String> {
    check_access_flags(item, html)?;

    let src = stream_url(item).ok_or("This CBS News page has no playable video stream")?;
    let is_mp4 = item["format"].as_str().is_some_and(|f| f.eq_ignore_ascii_case("video/mp4"))
        || determine_ext(&src, "").eq_ignore_ascii_case("mp4");
    let is_live = force_live
        || item["type"].as_str() == Some("live")
        || item["isLive"].as_bool() == Some(true)
        || item["duration"].as_i64().is_some_and(|d| d < 0);

    let mut subtitles = json_subtitles(item);
    let format: Format = if is_mp4 {
        file_format("mp4", &src, "mp4")
    } else {
        if let Some(client) = http {
            let (master_body, master_url) = check_hls_master(client, &src, item, html)?;
            if !is_live && subtitles.is_empty() {
                subtitles = hls_webvtt_subtitles(client, &master_body, &master_url);
            }
        }
        hls_format(&src)
    };

    let id = item["mpxRefId"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| item["id"].as_str().filter(|s| !s.is_empty()).map(str::to_string))
        .or_else(|| item["id"].as_u64().map(|n| n.to_string()))
        .unwrap_or_else(|| fallback_id.to_string());

    let title = [
        item["fulltitle"].as_str(),
        item["title"].as_str(),
        item["canonicalTitle"].as_str(),
        item["headline"].as_str(),
    ]
    .into_iter()
    .flatten()
    .map(|s| unescape_html(s).trim().to_string())
    .find(|s| !s.is_empty())
    .or_else(|| meta(html, "og:title"))
    .or_else(|| meta(html, "twitter:title"))
    .unwrap_or_else(|| fallback_id.to_string());

    let uploader = item["uploader"]
        .as_str()
        .or_else(|| item["label"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let thumbnail = [
        item.pointer("/images/hd"),
        item.pointer("/images/sd"),
        item.pointer("/images/thumbnail_url_hd"),
        item.pointer("/images/thumbnail_url_sd"),
        item.get("thumbnail"),
        item.get("image"),
    ]
    .into_iter()
    .flatten()
    .find_map(http_url)
    .or_else(|| meta(html, "og:image"))
    .or_else(|| meta(html, "twitter:image"));

    let duration = if is_live { None } else { parse_item_duration(&item["duration"]) };

    Ok(Extracted::Media(Media {
        id,
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url: webpage_url.to_string(),
        thumbnail,
        formats: vec![format],
        subtitles,
        filename: None, live: is_live,
    }))
}

fn page_item(html: &str) -> Option<Value> {
    default_payload_item(html).or_else(|| data_video_player_item(html))
}

fn meta_video_item(html: &str) -> Option<Value> {
    let stream = meta(html, "og:video:secure_url")
        .or_else(|| meta(html, "og:video:url"))
        .or_else(|| meta(html, "twitter:player:stream"))
        .filter(|u| u.starts_with("https://") || u.starts_with("http://"))?;
    Some(json!({
        "video": stream,
        "title": meta(html, "og:title").or_else(|| meta(html, "twitter:title")),
        "thumbnail": meta(html, "og:image").or_else(|| meta(html, "twitter:image")),
    }))
}

fn check_page_error(status: u16, kind: &str) -> Result<(), String> {
    match status {
        200..=299 => Ok(()),
        404 => Err(format!("This CBS News {kind} was not found (HTTP 404)")),
        s => Err(format!("CBS News returned HTTP {s} for this {kind}")),
    }
}

fn extract_video(http: &Http, url: &str, slug: &str) -> Result<Extracted, String> {
    let page = http.get_cached(url, &[])?;
    check_page_error(page.status, "video")?;
    if let Some(item) = page_item(&page.body) {
        return build_media(Some(http), &item, &page.body, url, slug, false);
    }
    if let Some(geo) = geo_message(&Value::Null, &page.body) {
        return Err(geo);
    }
    if AUTH_TEXT.is_match(&page.body) {
        return Err("This CBS News video requires a TV-provider sign-in or subscription, which is not supported".into());
    }
    if slug == "live-cbsnews" || !meta(&page.body, "twitter:player").is_some_and(|p| p.contains("/video/live-cbsnews/")) {
        if let Some(item) = meta_video_item(&page.body) {
            return build_media(Some(http), &item, &page.body, url, slug, slug == "live-cbsnews");
        }
    }
    Err("This CBS News video page has no playable video".into())
}

fn extract_article(http: &Http, url: &str, slug: &str) -> Result<Extracted, String> {
    let page = http.get_cached(url, &[])?;
    check_page_error(page.status, "article")?;

    if let Some(item) = page_item(&page.body) {
        return build_media(Some(http), &item, &page.body, url, slug, false);
    }

    let player = meta(&page.body, "twitter:player");
    if let Some(ref player_url) = player {
        if let Some(Target::Video { locale, slug: vid_slug }) = parse_target(player_url) {
            if vid_slug == "live-cbsnews" {
                return Err("This CBS News article has no embedded main video".into());
            }
            let video_url = match locale {
                Some(loc) => format!("https://www.cbsnews.com/{loc}/video/{vid_slug}/"),
                None => format!("https://www.cbsnews.com/video/{vid_slug}/"),
            };
            if let Ok(vp) = http.get_cached(&video_url, &[]) {
                if vp.status < 400 {
                    if let Some(item) = page_item(&vp.body) {
                        return build_media(Some(http), &item, &vp.body, url, &vid_slug, false);
                    }
                }
            }
        }
    }

    if !player.as_deref().is_some_and(|p| p.contains("/video/live-cbsnews/")) {
        if let Some(item) = meta_video_item(&page.body) {
            return build_media(Some(http), &item, &page.body, url, slug, false);
        }
    }

    if let Some(geo) = geo_message(&Value::Null, &page.body) {
        return Err(geo);
    }
    if AUTH_TEXT.is_match(&page.body) {
        return Err("This CBS News video requires a TV-provider sign-in or subscription, which is not supported".into());
    }
    Err("This CBS News article has no embedded main video".into())
}

fn extract_live(http: &Http, url: &str, locale: Option<&str>) -> Result<Extracted, String> {
    let fallback_id = locale.unwrap_or("cbsn-us");
    let page_body = match http.get_cached(url, &[]) {
        Ok(page) => {
            check_page_error(page.status, "live page")?;
            if let Some(item) = page_item(&page.body) {
                return build_media(Some(http), &item, &page.body, url, fallback_id, true);
            }
            page.body
        }
        Err(_) => String::new(),
    };

    if let Some(edition) = edition_for_locale(locale) {
        let api_url = format!("{RUNDOWN_API}?partner=cbsnsite&edition={edition}&type=live");
        if let Ok(data) = http.get_json(&api_url, &[]) {
            if let Some(item) = data.pointer("/navigation/data/0").filter(|v| v.is_object()) {
                return build_media(Some(http), item, &page_body, url, edition, true);
            }
        }
    }

    Err("This CBS News live stream is not available".into())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match parse_target(url).ok_or(
        "Unsupported CBS News link: expected a video page (cbsnews.com/video/<slug>/), an article (cbsnews.com/news/<slug>/), or live stream (cbsnews.com/live/)",
    )? {
        Target::Video { slug, .. } => extract_video(http, url, &slug),
        Target::Article { slug, .. } => extract_article(http, url, &slug),
        Target::Live { locale } => extract_live(http, url, locale.as_deref()),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        build_media, data_video_player_item, default_payload_item, has_drm_tag, matches, parse_target, Target,
    };
    use crate::model::{Extracted, Protocol};
    use serde_json::json;

    #[test]
    fn hosts() {
        assert!(matches("cbsnews.com"));
        assert!(matches("www.cbsnews.com"));
        assert!(!matches("paramountplus.com"));
        assert!(!matches("example.com"));
    }

    #[test]
    fn targets() {
        assert_eq!(
            parse_target("https://www.cbsnews.com/video/nyc-subway-getting-more-dangerous-why/"),
            Some(Target::Video { locale: None, slug: "nyc-subway-getting-more-dangerous-why".into() })
        );
        assert_eq!(
            parse_target("https://www.cbsnews.com/newyork/video/citi-bike-rates/?embed=1"),
            Some(Target::Video { locale: Some("newyork".into()), slug: "citi-bike-rates".into() })
        );
        assert_eq!(
            parse_target("https://www.cbsnews.com/live/video/20230330171655-story/"),
            Some(Target::Video { locale: None, slug: "20230330171655-story".into() })
        );
        assert_eq!(
            parse_target("https://www.cbsnews.com/news/nvidia-ai-chips-china-military/"),
            Some(Target::Article { locale: None, slug: "nvidia-ai-chips-china-military".into() })
        );
        assert_eq!(
            parse_target("https://www.cbsnews.com/newyork/news/citi-bike-capped-rides/"),
            Some(Target::Article { locale: Some("newyork".into()), slug: "citi-bike-capped-rides".into() })
        );
        assert_eq!(
            parse_target("https://www.cbsnews.com/live/"),
            Some(Target::Live { locale: None })
        );
        assert_eq!(
            parse_target("https://www.cbsnews.com/newyork/live"),
            Some(Target::Live { locale: Some("newyork".into()) })
        );
        assert_eq!(parse_target("https://www.cbsnews.com/video/"), None);
        assert_eq!(parse_target("https://www.cbsnews.com/news/"), None);
        assert_eq!(parse_target("https://www.cbsnews.com/video/xhr/collection/component/live-channels/"), None);
        assert_eq!(parse_target("https://www.cbsnews.com/60-minutes/"), None);
    }

    #[test]
    fn parses_default_payload_and_data_video_player() {
        let html = r#"<script>CBSNEWS.defaultPayload = {"type":"video","items":[{"id":"abc","fulltitle":"Test &amp; Title","duration":275,"video":"https://prod.vodvideo.cbsnews.com/x/master.m3u8","captions":"https://assets1.cbsnewsstatic.com/x.vtt","images":{"hd":"https://assets1.cbsnewsstatic.com/thumb.jpg"}}]};</script>"#;
        let item = default_payload_item(html).unwrap();
        let Extracted::Media(m) = build_media(None, &item, html, "https://www.cbsnews.com/video/test/", "test", false).unwrap() else {
            panic!("expected media");
        };
        assert_eq!(m.id, "abc");
        assert_eq!(m.title, "Test & Title");
        assert_eq!(m.duration, Some(275));
        assert_eq!(m.thumbnail.as_deref(), Some("https://assets1.cbsnewsstatic.com/thumb.jpg"));
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert_eq!(m.subtitles.len(), 1);
        assert_eq!(m.subtitles[0].ext, "vtt");

        let attr_html = r#"<div data-video-player="{&quot;video&quot;:&quot;https://prod.vodvideo.cbsnews.com/y/master.m3u8&quot;,&quot;title&quot;:&quot;Attr Video&quot;,&quot;captions&quot;:&quot;https://assets1.cbsnewsstatic.com/x.adb_xml&quot;}"></div>"#;
        let attr_item = data_video_player_item(attr_html).unwrap();
        let Extracted::Media(m2) = build_media(None, &attr_item, attr_html, "https://www.cbsnews.com/news/test/", "test", false).unwrap() else {
            panic!("expected media");
        };
        assert_eq!(m2.title, "Attr Video");
        assert!(m2.subtitles.is_empty(), "adb_xml captions must be skipped");
    }

    #[test]
    fn live_has_no_duration_and_gates_fail() {
        let live_item = json!({
            "id": "live-1",
            "type": "live",
            "title": "CBS News 24/7",
            "duration": -1,
            "video": "https://news20e7hhcb.airspace-cdn.cbsivideo.com/index.m3u8"
        });
        let Extracted::Media(m) = build_media(None, &live_item, "", "https://www.cbsnews.com/live/", "cbsn-us", true).unwrap() else {
            panic!("expected media");
        };
        assert_eq!(m.duration, None);

        let gated = json!({ "allAccessBlock": true, "title": "Gated" });
        let err = build_media(None, &gated, "", "https://www.cbsnews.com/video/x/", "x", false).unwrap_err();
        assert!(err.contains("TV-provider"));

        let geo = json!({ "geo": { "countries": ["US"], "blacklist": false }, "title": "Geo" });
        let gerr = build_media(None, &geo, "", "https://www.cbsnews.com/video/x/", "x", false).unwrap_err();
        assert!(gerr.contains("geo-restricted") && gerr.contains("US"));

        assert!(has_drm_tag("#EXTM3U\n#EXT-X-SESSION-KEY:METHOD=SAMPLE-AES,URI=\"skd://x\",KEYFORMAT=\"com.apple.streamingkeydelivery\"\n"));
        assert!(!has_drm_tag("#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"https://example.com/k\"\n"));
    }
}
