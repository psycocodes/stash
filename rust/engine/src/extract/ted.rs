//! TED talks from the talk page's Next.js data (`videoData`): the HLS master (all sizes,
//! separate audio) and the progressive H.264 fallback; talks hosted elsewhere (YouTube) go
//! to that extractor. Captions are the HLS master's SUBTITLES renditions: each is a playlist
//! of WebVTT segments, merged when downloaded.
//!
//! Independent implementation; yt-dlp's `ted.py` (Unlicense) was read for the field names.
//! Verified live on 2026-12-15.

use super::{file_format, hls_format};
use crate::hls;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Subtitle};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "ted";

pub fn matches(host: &str) -> bool {
    matches!(host, "ted.com" | "www.ted.com" | "embed.ted.com" | "embed-ssl.ted.com")
}

fn slug(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    Regex::new(r"^/talks(?:/lang/[^/]+)?/([\w-]+)").unwrap().captures(u.path()).map(|c| c[1].to_string())
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let slug = slug(url).ok_or("Unsupported TED link: expected a talk (ted.com/talks/<name>)")?;
    let page = http.get(&format!("https://www.ted.com/talks/{slug}"), &[])?;
    if page.status >= 400 {
        return Err(format!("TED answered HTTP {} for this talk", page.status));
    }
    let next: Value = Regex::new(r#"(?s)<script id="__NEXT_DATA__"[^>]*>(.*?)</script>"#)
        .unwrap()
        .captures(&page.body)
        .and_then(|c| serde_json::from_str(&c[1]).ok())
        .ok_or("TED's page layout changed (no __NEXT_DATA__)")?;
    let v = next.pointer("/props/pageProps/videoData").filter(|v| v.is_object()).ok_or("This TED talk has no video data")?;
    // videoPlayerData is sometimes a JSON string inside the JSON.
    let pd: Value = match &v["videoPlayerData"] {
        Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
        x => x.clone(),
    };
    let mut formats: Vec<Format> = Vec::new();
    let master = pd.pointer("/resources/hls/stream").and_then(Value::as_str).or(v["hlsUrl"].as_str());
    if let Some(h) = master {
        formats.push(hls_format(h));
    }
    for r in pd.pointer("/resources/h264").and_then(Value::as_array).into_iter().flatten() {
        if let Some(f) = r["file"].as_str() {
            let mut x = file_format(&format!("http-{}k", r["bitrate"].as_u64().unwrap_or(0)), f, "mp4");
            x.vcodec = Some("avc1".into());
            x.acodec = Some("mp4a".into());
            x.bitrate = r["bitrate"].as_u64().map(|k| k * 1000);
            formats.push(x);
        }
    }
    if formats.is_empty() {
        if let Some(code) = pd.pointer("/external/code").and_then(Value::as_str).filter(|_| pd.pointer("/external/service").and_then(Value::as_str) == Some("YouTube")) {
            return super::extract(http, &format!("https://www.youtube.com/watch?v={code}"), opts);
        }
        return Err("This TED talk has no playable video".into());
    }
    Ok(Extracted::Media(Media {
        id: v["id"].as_str().map(str::to_string).unwrap_or(slug.clone()),
        title: v["title"].as_str().unwrap_or(&slug).to_string(),
        uploader: v["presenterDisplayName"].as_str().map(str::to_string),
        duration: v["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: format!("https://www.ted.com/talks/{slug}"),
        thumbnail: pd["thumb"].as_str().map(|t| t.split('?').next().unwrap_or(t).to_string()),
        formats,
        subtitles: master.map(|m| captions(http, m)).unwrap_or_default(),
        filename: None, live: false,
    }))
}

/// Caption tracks listed in the HLS master. A failed master fetch means no captions, not a failed talk.
fn captions(http: &Http, master: &str) -> Vec<Subtitle> {
    let Ok(page) = http.get_cached(master, &[]) else { return vec![] };
    hls::subtitle_renditions(&page.body, &page.final_url)
        .into_iter()
        .map(|(lang, name, url)| Subtitle { lang, name, url, ext: "vtt".into(), auto: false })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn slugs() {
        assert_eq!(super::slug("https://www.ted.com/talks/candace_parker_how_to_break_down_barriers").as_deref(), Some("candace_parker_how_to_break_down_barriers"));
        assert_eq!(super::slug("https://www.ted.com/talks/lang/fr/some_talk?x=1").as_deref(), Some("some_talk"));
        assert_eq!(super::slug("https://www.ted.com/series/small_thing_big_idea"), None);
    }
}
