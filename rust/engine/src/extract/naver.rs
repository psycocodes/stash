//! NAVER TV clips (`tv.naver.com/v/<n>` and `tv.naver.com/h/<n>`, plus the `m.naver.com/shorts/`
//! viewer they redirect to). `tv.naver.com` answers a 307 to the shorts viewer, whose
//! `seedMediaId` the Clip Viewer card API turns into formats: progressive MP4 renditions, or HLS
//! where a representation names an `nvod:m3u` playlist. Channel pages, NAVER Clip and other
//! NAVER services are not supported.
//!
//! Independent implementation; yt-dlp's `naver.py` (Unlicense) was read for the card endpoint and
//! the representation rules. Verified live on 2026-12-15: `tv.naver.com/v/81652` and
//! `tv.naver.com/h/60362569` both redirected to a shorts URL, and the card API answered for both
//! seeds. Only the JSON was read; no media bytes were downloaded.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use serde_json::Value;

pub const NAME: &str = "naver";

const CARD: &str = "https://creatorhub-api.naver.com/api/v9.0/clipviewer/card";

pub fn matches(host: &str) -> bool {
    matches!(host, "tv.naver.com" | "m.naver.com")
}

/// `(seedMediaId, serviceType)` from a shorts viewer URL. `m.naver.com` pages without a seed
/// (news, search) are not clips and return `None`.
fn seed_of(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    if u.host_str()? != "m.naver.com" || !u.path().starts_with("/shorts") {
        return None;
    }
    let get = |k: &str| u.query_pairs().find(|(key, _)| key.as_ref() == k).map(|(_, v)| v.into_owned());
    let seed = get("seedMediaId").filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit()))?;
    Some((seed, get("serviceType").unwrap_or_default()))
}

/// The viewer's `serviceType` → the card API's name for it (yt-dlp's `_SERVICE_TYPE_MAP`).
fn card_service(s: &str) -> Option<&'static str> {
    Some(match s {
        "NTV" | "NOW" | "NAVER_TV" => "NAVER_TV",
        "BLOG" | "MOMENT" => "BLOG",
        "MYPLACE" | "MY_PLACE" => "MY_PLACE",
        "SHOPPING" | "SHOPPINGLIVE" => "SHOPPING",
        "CHZZK" => "CHZZK",
        "CLIP" => "CLIP",
        "ENTER" => "ENTER",
        "KNOWLEDGE" => "KNOWLEDGE",
        "KNOWLEDGE_PLUS" => "KNOWLEDGE_PLUS",
        "NEWS" => "NEWS",
        "SPORTS" => "SPORTS",
        _ => return None,
    })
}

fn arr(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// The card's numbers are strings in the MPD attributes (`"1146151"`) but numbers elsewhere.
fn num(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

/// `"avc1.4d401f,mp4a.40.2"` → video and audio codec; an absent one is `None` (the model's "no stream").
fn codecs(s: &str) -> (Option<String>, Option<String>) {
    let (mut video, mut audio) = (None, None);
    for c in s.split(',').map(str::trim).filter(|c| !c.is_empty()) {
        if c.starts_with("mp4a") {
            audio = Some(c.to_string());
        } else {
            video = Some(c.to_string());
        }
    }
    (video, audio)
}

fn renditions(content: &Value) -> Vec<Format> {
    let mut out = Vec::new();
    for rep in arr(&content["vod"]["playback"]["MPD"])
        .flat_map(|m| arr(&m["Period"]))
        .flat_map(|p| arr(&p["AdaptationSet"]))
        .flat_map(|a| arr(&a["Representation"]))
    {
        let id = rep["@id"].as_str().unwrap_or("rep");
        let base = rep["BaseURL"][0].as_str().unwrap_or("");
        let ext = ytdlp_utils::determine_ext(base, "");
        let mut f = if matches!(ext.as_str(), "mp4" | "m4v" | "m4a") && !base.is_empty() {
            let ext = if ext == "m4v" { "mp4" } else { ext.as_str() };
            file_format(&format!("http-{id}"), base, ext)
        } else if let Some(m3u) = rep["@nvod:m3u"].as_str() {
            let mut f = hls_format(m3u);
            f.id = format!("hls-{id}");
            f
        } else {
            continue;
        };
        let (video, audio) = codecs(rep["@codecs"].as_str().unwrap_or(""));
        f.vcodec = video;
        f.acodec = audio;
        f.height = num(&rep["@height"]).map(|h| h as u32);
        f.fps = rep["@frameRate"].as_str().and_then(|x| x.parse::<f64>().ok()).map(|x| x.round() as u32);
        f.bitrate = num(&rep["@bandwidth"]);
        out.push(f);
    }
    out
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let is_tv = url::Url::parse(url).ok().is_some_and(|u| u.host_str() == Some("tv.naver.com"));
    // tv.naver.com/v|h/<n> answers a 307 to the shorts viewer; the final URL carries the seed.
    let viewer = if is_tv { http.get(url, &[])?.final_url } else { url.to_string() };
    let (seed, service) = seed_of(&viewer)
        .ok_or("Unsupported NAVER link: expected a NAVER TV clip (tv.naver.com/v/<n> or /h/<n>)")?;
    let service = card_service(&service).ok_or_else(|| format!("Unsupported NAVER service type: {service}"))?;
    let card = http.get_json(&format!("{CARD}?seedMediaId={seed}&serviceType={service}"), &[("Referer", "https://m.naver.com/")])?;
    let content = &card["body"]["card"]["content"];
    if let Some(err) = content["error"].as_object() {
        let msg = err.get("errorTitle").and_then(Value::as_str).unwrap_or("unavailable");
        return Err(format!("NAVER TV says: {}", ytdlp_utils::clean_html(msg)));
    }
    let formats = renditions(content);
    if formats.is_empty() {
        return Err("NAVER TV gave no playable formats (the clip may be private or removed)".into());
    }
    let title = ["title", "description"]
        .iter()
        .map(|k| ytdlp_utils::clean_html(content[*k].as_str().unwrap_or("")))
        .find(|t| !t.is_empty())
        .unwrap_or_else(|| seed.clone());
    Ok(Extracted::Media(Media {
        id: seed,
        title: title.chars().take(72).collect(),
        uploader: content["channel"]["channelName"].as_str().map(str::to_string),
        duration: content["videoQuality"]["duration"].as_f64().map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: content["thumbnailImageUrl"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{card_service, codecs, seed_of};

    #[test]
    fn seeds() {
        let (seed, service) = seed_of("https://m.naver.com/shorts/?seedMediaId=4B40C2B7F4BC7C7BBA5237C5E3CED1ADEAF5&serviceType=NTV&recType=AIRS").unwrap();
        assert_eq!((seed.as_str(), service.as_str()), ("4B40C2B7F4BC7C7BBA5237C5E3CED1ADEAF5", "NTV"));
        assert!(seed_of("https://m.naver.com/news/123").is_none());
        assert!(seed_of("https://m.naver.com/shorts/?seedMediaId=xyz").is_none());
        assert_eq!(card_service("NTV"), Some("NAVER_TV"));
        assert_eq!(card_service("CLIP"), Some("CLIP"));
        assert_eq!(card_service("MOMENT"), Some("BLOG"));
        assert_eq!(card_service("X"), None);
    }

    #[test]
    fn codec_split() {
        assert_eq!(codecs("avc1.4d401f,mp4a.40.2"), (Some("avc1.4d401f".into()), Some("mp4a.40.2".into())));
        assert_eq!(codecs("mp4a.40.2"), (None, Some("mp4a.40.2".into())));
    }
}
