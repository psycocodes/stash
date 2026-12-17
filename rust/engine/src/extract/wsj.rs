//! Wall Street Journal and Barron's videos: `wsj.com/video/<slug>/<GUID>.html`,
//! `barrons.com/video/.../<GUID>`, and `video-api.wsj.com/api-video/player/iframe.html?guid=<GUID>`.
//!
//! The video id is the GUID in the link, so the page itself (which answers HTTP 401 to non-browser
//! clients) is never fetched: WSJ's public video API (`find_all_videos.asp?type=guid`) answers with
//! the HLS master and the progressive MP4 renditions (up to 1080p), title, duration and poster.
//! Links without a GUID go to generic discovery. Independent implementation; yt-dlp's `wsj.py`
//! (Unlicense) was read for the API query.

use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;
use super::{file_format, hls_format};

pub const NAME: &str = "wsj";

const API: &str = "https://video-api.wsj.com/api-video/find_all_videos.asp?type=guid&count=1&fields=type,hls,videoMP4List,thumbnailList,author,description,name,duration,titletag";

pub fn matches(host: &str) -> bool {
    matches!(host, "wsj.com" | "www.wsj.com" | "barrons.com" | "www.barrons.com" | "video-api.wsj.com")
}

fn is_guid(s: &str) -> bool {
    s.len() == 36 && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

/// The GUID of a video link: `guid=` in the iframe player, else the last path segment of `/video/...`.
fn guid(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    if let Some((_, g)) = u.query_pairs().find(|(k, _)| k.eq_ignore_ascii_case("guid")) {
        return is_guid(&g).then(|| g.to_ascii_uppercase());
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if segs.first() != Some(&"video") {
        return None;
    }
    let last = segs.last()?;
    let g = last.strip_suffix(".html").unwrap_or(last);
    is_guid(g).then(|| g.to_ascii_uppercase())
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let Some(g) = guid(url) else {
        // Depth 2: plain media discovery only, so a page whose embed points back here cannot loop.
        return super::generic::extract(http, url, opts, 2);
    };
    let page = http.get(&format!("{API}&query={g}"), &[])?;
    if page.status >= 400 {
        return Err(format!("WSJ returned HTTP {} for this video", page.status));
    }
    let feed: Value = serde_json::from_str(&page.body).map_err(|e| format!("WSJ's video API gave invalid JSON: {e}"))?;
    from_item(feed["items"].get(0), &g, url)
}

fn from_item(item: Option<&Value>, guid: &str, url: &str) -> Result<Extracted, String> {
    let item = item.filter(|i| i.is_object()).ok_or("WSJ has no video with this id")?;
    let mut formats = Vec::new();
    if let Some(h) = item["hls"].as_str().filter(|u| u.starts_with("https://")) {
        formats.push(hls_format(h));
    }
    for v in item["videoMP4List"].as_array().into_iter().flatten() {
        let Some(u) = v["url"].as_str().filter(|u| u.starts_with("https://")) else { continue };
        let tbr = v["bitrate"].as_u64().unwrap_or(0);
        let mut f = file_format(&format!("mp4-{tbr}"), u, "mp4");
        f.height = v["height"].as_u64().map(|h| h as u32);
        f.fps = v["fps"].as_u64().map(|h| h as u32);
        f.bitrate = (tbr > 0).then_some(tbr * 1000);
        formats.push(f);
    }
    if formats.is_empty() {
        return Err("This WSJ video has no playable stream".into());
    }
    let s = |k: &str| item[k].as_str().map(str::trim).filter(|s| !s.is_empty());
    let thumbnail = item["thumbnailList"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| t["url"].as_str().is_some_and(|u| u.starts_with("https://")))
        .max_by_key(|t| t["width"].as_u64().unwrap_or(0))
        .and_then(|t| t["url"].as_str().map(str::to_string));
    Ok(Extracted::Media(Media {
        id: guid.into(),
        title: s("name").or_else(|| s("titletag")).unwrap_or(guid).into(),
        uploader: s("author").map(str::to_string),
        duration: item["duration"].as_str().and_then(|d| d.parse::<f64>().ok()).or(item["duration"].as_f64()).filter(|&d| d > 0.0).map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;
    use serde_json::json;

    const G: &str = "1BD01A4C-BFE8-40A5-A42F-8A8AF9898B1A";

    #[test]
    fn guids() {
        assert!(matches("www.wsj.com") && matches("video-api.wsj.com") && !matches("wsj.example.com"));
        let iframe = format!("http://video-api.wsj.com/api-video/player/iframe.html?guid={}", G.to_lowercase());
        assert_eq!(guid(&iframe).as_deref(), Some(G));
        assert_eq!(guid(&format!("https://www.wsj.com/video/bills-coach/{G}.html")).as_deref(), Some(G));
        assert_eq!(guid(&format!("https://www.barrons.com/video/a/b/{G}")).as_deref(), Some(G));
        assert_eq!(guid("https://www.wsj.com/articles/some-story-123"), None);
        assert_eq!(guid("https://www.wsj.com/video/series/wsj-whats-news"), None);
    }

    #[test]
    fn item_formats() {
        let item = json!({"name": "Bills Coach", "author": "jdesai", "duration": "90",
            "hls": "https://m.wsj.net/video/x/hls/manifest-hd-wifi.m3u8",
            "videoMP4List": [{"url": "https://m.wsj.net/v_ec5064k.mp4", "bitrate": 5064, "width": 1920, "height": 1080, "fps": 30},
                             {"url": "http://insecure/x.mp4", "bitrate": 1}],
            "thumbnailList": [{"url": "https://m.wsj.net/s.jpg", "width": 120}, {"url": "https://m.wsj.net/l.jpg", "width": 960}]});
        let Extracted::Media(m) = from_item(Some(&item), G, "u").unwrap() else { panic!() };
        assert_eq!((m.title.as_str(), m.duration, m.uploader.as_deref()), ("Bills Coach", Some(90), Some("jdesai")));
        assert_eq!(m.formats.len(), 2);
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert_eq!((m.formats[1].height, m.formats[1].bitrate), (Some(1080), Some(5_064_000)));
        assert_eq!(m.thumbnail.as_deref(), Some("https://m.wsj.net/l.jpg"));
    }

    #[test]
    fn missing_video() {
        assert!(from_item(None, G, "u").is_err());
        assert!(from_item(Some(&json!({"name": "x"})), G, "u").is_err());
    }
}
