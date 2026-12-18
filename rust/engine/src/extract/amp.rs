//! Akamai Adaptive Media Player (AMP) feeds, the JSON (or JSONP) item feeds that Fox News and
//! ABC News publish for their players: `channel.item` with a `media-group` holding the title,
//! HLS or progressive `media-content` entries, thumbnails and sub-title tracks.
//!
//! Shared helper for `foxnews.rs` and `abcnews.rs`; not a site of its own. Independent
//! implementation; yt-dlp's `amp.py` (Unlicense) was read for the feed layout. HDS (`f4m`)
//! entries are skipped, and so are caption tracks that are not WebVTT or SRT.

use super::{file_format, hls_format};
use crate::model::{Media, Subtitle};
use serde_json::Value;
use ytdlp_utils::{determine_ext, mimetype2ext, parse_duration};

/// The JSON value inside `callback({...})`, or the text itself when it is plain JSON.
fn strip_jsonp(text: &str) -> &str {
    let t = text.trim();
    if t.starts_with('{') {
        return t;
    }
    match (t.find('('), t.rfind(')')) {
        (Some(a), Some(b)) if a < b => t[a + 1..b].trim(),
        _ => t,
    }
}

/// `item[name]` read the way AMP players do: the media group's `media-<name>`, the item's
/// `media-<name>`, then the item's plain `<name>`.
fn node<'a>(item: &'a Value, name: &str) -> Option<&'a Value> {
    let key = format!("media-{name}");
    let group = item.get("media-group").filter(|g| g.is_object()).unwrap_or(item);
    [group.get(&key), item.get(&key), item.get(name)].into_iter().flatten().find(|v| !v.is_null())
}

/// An object or an array of objects, as a list.
fn many(v: Option<&Value>) -> Vec<&Value> {
    match v {
        Some(Value::Array(a)) => a.iter().collect(),
        Some(o @ Value::Object(_)) => vec![o],
        _ => vec![],
    }
}

/// A media item from a feed's text. `extractor` and `webpage_url` come from the calling site.
pub(crate) fn media(text: &str, extractor: &str, webpage_url: &str) -> Result<Media, String> {
    let feed: Value = serde_json::from_str(strip_jsonp(text)).map_err(|e| format!("The player feed is not valid JSON: {e}"))?;
    let item = feed.pointer("/channel/item").filter(|i| i.is_object()).ok_or_else(|| {
        feed["error"].as_str().map_or_else(|| "The player feed has no video".to_string(), |e| format!("The site says: {e}"))
    })?;
    let id = match &item["guid"] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return Err("The player feed has no video id".into()),
    };

    let mut formats = Vec::new();
    let mut duration = None;
    let mut seen = Vec::new();
    for entry in many(node(item, "content")) {
        let a = &entry["@attributes"];
        let Some(url) = a["url"].as_str().filter(|u| u.starts_with("http")) else { continue };
        if seen.contains(&url) {
            continue;
        }
        seen.push(url);
        duration = duration.or_else(|| match &a["duration"] {
            Value::String(s) => parse_duration(s),
            Value::Number(n) => n.as_f64(),
            _ => None,
        });
        let ext = a["type"].as_str().map(mimetype2ext).filter(|e| !e.is_empty()).unwrap_or_else(|| determine_ext(url, ""));
        match ext.as_str() {
            "m3u8" => formats.push(hls_format(url)),
            "f4m" => {}
            _ => {
                let label = entry["media-category"]["@attributes"]["label"].as_str().unwrap_or("direct").to_ascii_lowercase();
                let ext = if ext.is_empty() { "mp4".to_string() } else { ext };
                let mut f = file_format(&label, url, &ext);
                f.bitrate = a["bitrate"].as_str().and_then(|b| b.parse::<u64>().ok()).or(a["bitrate"].as_u64()).map(|k| k * 1000);
                f.filesize = a["fileSize"].as_str().and_then(|b| b.parse().ok()).or(a["fileSize"].as_u64());
                formats.push(f);
            }
        }
    }
    // Progressive entries are low-rate (or whole-programme) files next to the adaptive playlist: fallback only.
    if formats.iter().any(|f| f.protocol == crate::model::Protocol::Hls) {
        formats.retain(|f| f.protocol == crate::model::Protocol::Hls);
    }
    if formats.is_empty() {
        return Err("The player feed lists no playable stream".into());
    }

    let subtitles = many(node(item, "subTitle"))
        .into_iter()
        .filter_map(|s| {
            let a = &s["@attributes"];
            let url = a["href"].as_str().filter(|u| u.starts_with("http"))?;
            let ext = match a["type"].as_str().map(mimetype2ext).as_deref() {
                Some("vtt") => "vtt".to_string(),
                Some("srt") => "srt".to_string(),
                _ => return None,
            };
            let lang = a["lang"].as_str().filter(|l| !l.is_empty()).unwrap_or("en").to_string();
            Some(Subtitle { name: lang.clone(), lang, url: url.into(), ext, auto: false })
        })
        .collect();

    let text_of = |name: &str| node(item, name).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
    let thumbnail = many(node(item, "thumbnail"))
        .into_iter()
        .filter_map(|t| t["@attributes"]["url"].as_str())
        .find(|u| u.starts_with("http"))
        .map(|u| u.replace("http://", "https://"));
    Ok(Media {
        title: text_of("title").map(ytdlp_utils::clean_html).unwrap_or_else(|| id.clone()),
        id,
        uploader: None,
        duration: duration.filter(|&d| d > 0.0).map(|d| d.round() as u64),
        extractor: extractor.into(),
        webpage_url: item["canonicalUrl"].as_str().or(item["link"].as_str()).filter(|u| u.starts_with("https://")).unwrap_or(webpage_url).into(),
        thumbnail,
        formats,
        subtitles,
        filename: None, live: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;

    const FOX: &str = r#"uid_1({"channel":{"item":{"guid":"6320653836112","title":"x","link":"https://www.foxnews.com/video/6320653836112",
      "media-group":{
        "media-subTitle":{"@attributes":{"type":"text/vtt","lang":"en-us","href":"https://vod.example/text.vtt"}},
        "media-content":[{"@attributes":{"isDefault":true,"url":"https://m.example/10s/master.m3u8?t=1","duration":"404","type":"application/x-mpegURL"}}],
        "media-title":"Tucker &amp; friends","media-thumbnail":{"@attributes":{"url":"http://img.example/i.jpg"}}}}}})"#;

    const ABC: &str = r#"{"channel":{"item":{"guid":"20411932","canonicalUrl":"https://abcnews.com/video/20411932/","media-group":{
      "media-content":[
        {"@attributes":{"url":"https://s.example/a/manifest.f4m","type":"video/f4m","duration":180}},
        {"@attributes":{"url":"https://s.example/a/playlist.m3u8","type":"application/x-mpegURL","duration":180}},
        {"@attributes":{"url":"https://o.example/a_700.mp4","type":"video/mp4","duration":180},"media-category":{"@attributes":{"label":"PDL_MED"}}},
        {"@attributes":{"url":"https://o.example/a_700.mp4","type":"video/mp4","duration":180},"media-category":{"@attributes":{"label":"PDL_LOW"}}}],
      "media-title":"'This Week' Exclusive",
      "media-subTitle":{"@attributes":{"type":"application/ttml+xml","lang":"en","href":"https://abcnews.com/xmldata/caption?id=1"}}}}}}"#;

    #[test]
    fn jsonp() {
        assert_eq!(strip_jsonp("cb({\"a\":1})"), "{\"a\":1}");
        assert_eq!(strip_jsonp(" {\"a\":1} "), "{\"a\":1}");
    }

    #[test]
    fn fox_hls_and_vtt() {
        let m = media(FOX, "foxnews", "https://x/").unwrap();
        assert_eq!((m.id.as_str(), m.title.as_str(), m.duration), ("6320653836112", "Tucker & friends", Some(404)));
        assert_eq!(m.formats.len(), 1);
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert_eq!((m.subtitles[0].ext.as_str(), m.subtitles[0].lang.as_str()), ("vtt", "en-us"));
        assert_eq!(m.thumbnail.as_deref(), Some("https://img.example/i.jpg"));
        assert_eq!(m.webpage_url, "https://www.foxnews.com/video/6320653836112");
    }

    #[test]
    fn abc_skips_hds_dedupes_and_drops_ttml() {
        let m = media(ABC, "abcnews", "https://x/").unwrap();
        assert_eq!(m.formats.iter().map(|f| f.protocol).collect::<Vec<_>>(), vec![Protocol::Hls], "HLS wins over progressive");
        assert_eq!(m.duration, Some(180));
        assert!(m.subtitles.is_empty());
        assert_eq!(m.webpage_url, "https://abcnews.com/video/20411932/");
    }

    #[test]
    fn errors() {
        assert_eq!(media("{\"error\":\"not found\"}", "x", "u").unwrap_err(), "The site says: not found");
        assert!(media("nope", "x", "u").is_err());
        assert!(media("{\"channel\":{\"item\":{\"guid\":\"1\"}}}", "x", "u").is_err());
    }
}
