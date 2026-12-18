//! TikTok videos from the web page's rehydration JSON (`__UNIVERSAL_DATA_FOR_REHYDRATION__` →
//! `webapp.video-detail` → `itemInfo.itemStruct`): the per-bitrate play addresses, the plain
//! play address, the watermarked download address and the soundtrack. TikTok's video CDN
//! checks the cookies the page sets (`tt_chain_token`), so they ride along on every format.
//!
//! Written from yt-dlp's `tiktok.py` (Unlicense), read 2026-12-15; the bot-check page yt-dlp
//! solves is reported, not solved. tiktok.com is blocked at the network level in India (not a
//! per-video geo-lock). Verified 2026-12-16 from a Romanian VPN exit: probe and full download
//! of `/@hankgreen1/video/7047596209028074758` (h264 576x1024 + aac, 21 s, ffmpeg decode clean);
//! a video TikTok blocks for that network answers status 10204 and is reported as such. The
//! old `vm.`/`vt.`/`/t/` test links from yt-dlp redirect to the home page (expired).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "tiktok";

static VIDEO_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:@[\w.-]*/video|embed(?:/v2)?|share/video)/(\d+)").unwrap());
static REHYDRATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<script[^>]+id="__UNIVERSAL_DATA_FOR_REHYDRATION__"[^>]*>(.*?)</script>"#).unwrap());
static RESOLUTION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"_(\d{3,4})p_").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "tiktok.com" | "www.tiktok.com" | "m.tiktok.com" | "vm.tiktok.com" | "vt.tiktok.com" | "www.tiktokv.com")
}

/// Numeric id of a video link (`/@user/video/<id>`, `/embed/<id>`, `/share/video/<id>`).
pub fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let c = VIDEO_PATH.captures(u.path())?;
    Some(c[1].to_string())
}

const PAGE_HEADERS: &[(&str, &str)] = &[
    ("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"),
    ("Accept-Language", "en-US,en;q=0.9"),
    ("Sec-Fetch-Mode", "navigate"),
];

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let mut url = url.to_string();
    if video_id(&url).is_none() {
        // vm.tiktok.com/<code>, vt.tiktok.com/<code>, tiktok.com/t/<code>: short links redirect.
        url = http.open(&url, &[], Some((0, Some(0))))?.final_url;
    }
    let id = video_id(&url).ok_or("Unsupported TikTok link: expected a video (…/@user/video/<id>)")?;
    let page = http.get(&format!("https://www.tiktok.com/@_/video/{id}"), PAGE_HEADERS)?;
    if url::Url::parse(&page.final_url).is_ok_and(|u| u.path() == "/login") {
        return Err("TikTok requires a login for this video".into());
    }
    let data: Value = REHYDRATION
        .captures(&page.body)
        .and_then(|c| serde_json::from_str(&c[1]).ok())
        .ok_or("TikTok sent a bot check instead of the video page; try again later")?;
    let detail = &data["__DEFAULT_SCOPE__"]["webapp.video-detail"];
    match detail["statusCode"].as_i64().unwrap_or(0) {
        0 => {}
        10216 | 10222 => return Err("This TikTok video is private".into()),
        10204 => return Err("TikTok blocks this network from this video".into()),
        s => return Err(format!("TikTok says the video is unavailable (status {s})")),
    }
    let item = &detail["itemInfo"]["itemStruct"];
    if !item["video"].is_object() {
        return Err(if item["imagePost"].is_object() { "TikTok photo posts are not supported yet".into() } else { "This TikTok post has no video".into() });
    }
    let formats = formats(item, &page.cookies);
    if formats.is_empty() {
        return Err("TikTok listed this video without a playable stream".into());
    }
    let author = item.pointer("/author/uniqueId").and_then(Value::as_str).map(str::to_string);
    let desc = item["desc"].as_str().unwrap_or("").trim();
    Ok(Extracted::Media(Media {
        title: if desc.is_empty() { format!("TikTok video #{id}") } else { desc.chars().take(100).collect() },
        id,
        uploader: author,
        duration: item.pointer("/video/duration").and_then(Value::as_u64),
        extractor: NAME.into(),
        webpage_url: url,
        thumbnail: item.pointer("/video/cover").and_then(Value::as_str).map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn formats(item: &Value, cookies: &str) -> Vec<Format> {
    let v = &item["video"];
    let (w, h) = (v["width"].as_u64().unwrap_or(0), v["height"].as_u64().unwrap_or(0));
    let mut out: Vec<Format> = Vec::new();
    let mut push = |id: String, u: &str, height: Option<u32>, size: Option<u64>, codec: &str, audio: bool| {
        let u = if u.starts_with("//") { format!("https:{u}") } else { u.to_string() };
        if !u.starts_with("http") || u.contains("://www.tiktok.com/") || out.iter().any(|f| f.url == u) {
            return;
        }
        let mut f = file_format(&id, &u, "mp4");
        f.vcodec = Some(codec.into());
        f.acodec = audio.then(|| "aac".into());
        f.height = height;
        f.filesize = size;
        out.push(f);
    };
    for (i, b) in v["bitrateInfo"].as_array().into_iter().flatten().enumerate() {
        let key = b.pointer("/PlayAddr/UrlKey").and_then(Value::as_str).unwrap_or("");
        // UrlKey looks like "<id>_h264_540p_..." or "..._bytevc1_1080p_..."; bytevc2 (VVC) is unplayable.
        let codec = if key.contains("bytevc2") { continue } else if key.contains("bytevc1") { "h265" } else { "h264" };
        let res = RESOLUTION.captures(key).and_then(|c| c[1].parse::<u64>().ok()).map(|r| if r == 540 { 576 } else { r });
        // The resolution names the short side.
        let height = res.map(|r| if w > 0 && h > w { r * h / w.max(1) } else { r } as u32);
        let size = b.pointer("/PlayAddr/DataSize").and_then(|x| x.as_u64().or_else(|| x.as_str()?.parse().ok()));
        for u in b.pointer("/PlayAddr/UrlList").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            let audio = !u.trim_end_matches('/').ends_with("/media-video-hvc1");
            push(format!("{codec}-{}-{i}", res.unwrap_or(0)), u, height, size, codec, audio);
        }
    }
    if let Some(u) = v["playAddr"].as_str() {
        push("play".into(), u, (h > 0).then_some(h as u32), None, "h264", true);
    }
    // The download address carries a watermark; keep it only as a last resort.
    if let Some(u) = v["downloadAddr"].as_str() {
        push("download".into(), u, None, None, "h264", true);
        let only = out.len() == 1;
        if let Some(f) = out.last_mut().filter(|f| f.id == "download") {
            f.preferred = only;
        }
    }
    for f in &mut out {
        f.headers = vec![("Referer".into(), "https://www.tiktok.com/".into())];
        if !cookies.is_empty() {
            f.headers.push(("Cookie".into(), cookies.to_string()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    /// Shape of a real page's `itemStruct.video` (captured 2026-12-16, URLs shortened).
    #[test]
    fn formats_from_real_item() {
        let item = serde_json::json!({"video": {"width": 576, "height": 1024, "playAddr": "https://v16.tiktokcdn-eu.com/play/",
            "downloadAddr": "https://v16.tiktokcdn-eu.com/dl/",
            "bitrateInfo": [
                {"PlayAddr": {"UrlKey": "v0_h264_540p_1000", "DataSize": "1234", "UrlList": ["https://v16.tiktokcdn-eu.com/a/"]}},
                {"PlayAddr": {"UrlKey": "v0_bytevc1_540p_900", "UrlList": ["https://v16.tiktokcdn-eu.com/b/media-video-hvc1"]}},
                {"PlayAddr": {"UrlKey": "v0_bytevc2_540p_800", "UrlList": ["https://v16.tiktokcdn-eu.com/c/"]}}]}});
        let f = super::formats(&item, "tt_chain_token=x");
        let ids: Vec<&str> = f.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["h264-576-0", "h265-576-1", "play", "download"]); // VVC dropped
        assert_eq!(f[0].height, Some(1024));
        assert_eq!(f[0].filesize, Some(1234));
        assert!(f[0].acodec.is_some() && f[1].acodec.is_none()); // hvc1 track has no audio
        assert!(f[0].headers.iter().any(|(k, v)| k == "Cookie" && v == "tt_chain_token=x"));
    }

    #[test]
    fn ids() {
        let v = |u: &str| super::video_id(u);
        assert_eq!(v("https://www.tiktok.com/@leenabhushan/video/6748451240264420610").as_deref(), Some("6748451240264420610"));
        assert_eq!(v("https://www.tiktok.com/embed/v2/7059698374567611694").as_deref(), Some("7059698374567611694"));
        assert_eq!(v("https://vm.tiktok.com/ZTR45GpSF/"), None);
    }

    #[test]
    fn formats_from_item() {
        let item: serde_json::Value = serde_json::from_str(r#"{"video":{"width":576,"height":1024,"playAddr":"https://v16.tiktokcdn.com/p.mp4",
            "downloadAddr":"https://v16.tiktokcdn.com/d.mp4","bitrateInfo":[
            {"PlayAddr":{"UrlKey":"v_h264_540p_1","DataSize":"1234","UrlList":["https://v16.tiktokcdn.com/a.mp4","https://www.tiktok.com/aweme/x"]}},
            {"PlayAddr":{"UrlKey":"v_bytevc2_720p_1","UrlList":["https://v16.tiktokcdn.com/vvc.mp4"]}}]}}"#).unwrap();
        let f = super::formats(&item, "tt_chain_token=abc");
        let ids: Vec<&str> = f.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, vec!["h264-576-0", "play", "download"]);
        assert_eq!((f[0].height, f[0].filesize), (Some(1024), Some(1234)));
        assert!(!f[2].preferred);
        assert!(f[0].headers.iter().any(|(k, v)| k == "Cookie" && v == "tt_chain_token=abc"));
    }
}
