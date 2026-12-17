//! Bilibili videos (BV/av ids, multi-part videos) without an account: metadata from
//! `x/web-interface/view`, streams from `x/player/playurl` with `try_look=1`, which lets
//! logged-out viewers have up to 1080p. Streams are DASH-style separate video (AVC, HEVC, AV1)
//! and audio files; the CDN wants a bilibili.com Referer. Multi-part videos without `?p=N`
//! become playlists of their parts.
//!
//! Independent implementation; yt-dlp's `bilibili.py` (Unlicense) was read for the endpoints,
//! `fnval` and `try_look`. Verified live on 2026-12-15.
//! shortcut: uses the unsigned playurl endpoint; if Bilibili starts enforcing WBI signatures
//! (yt-dlp signs with an md5 "w_rid"), port the signing then.

use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "bilibili";

const REFERER: (&str, &str) = ("Referer", "https://www.bilibili.com/");

pub fn matches(host: &str) -> bool {
    matches!(host, "bilibili.com" | "www.bilibili.com" | "m.bilibili.com" | "b23.tv")
}

/// `("BV…" or "av…", part number)` from a video link.
fn video_ref(url: &str) -> Option<(String, Option<usize>)> {
    let u = url::Url::parse(url).ok()?;
    // Event pages (`/festival/<name>?bvid=BV…`) name the video in the query.
    let bvid = u.query_pairs().find(|(k, _)| k == "bvid").map(|(_, v)| format!("/video/{v}"));
    let c = Regex::new(r"/video/(?:(BV[0-9A-Za-z]{10})|av(\d+))").unwrap().captures(bvid.as_deref().unwrap_or(u.path()))?;
    let key = match (c.get(1), c.get(2)) {
        (Some(bv), _) => bv.as_str().to_string(),
        (_, Some(av)) => format!("av{}", av.as_str()),
        _ => return None,
    };
    let part = u.query_pairs().find(|(k, _)| k == "p").and_then(|(_, v)| v.parse().ok());
    Some((key, part))
}

fn api(http: &Http, url: &str) -> Result<Value, String> {
    let r = http.get_json(url, &[REFERER])?;
    match r["code"].as_i64() {
        Some(0) => Ok(r["data"].clone()),
        Some(-404) | Some(62002) | Some(62004) => Err("This Bilibili video does not exist or was removed".into()),
        Some(-10403) => Err("This Bilibili video is not available in your region".into()),
        _ => Err(format!("Bilibili refused: {}", r["message"].as_str().unwrap_or("unknown error"))),
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let mut url = url.to_string();
    if video_ref(&url).is_none() {
        // b23.tv short links redirect to the video.
        url = http.open(&url, &[], Some((0, Some(0))))?.final_url;
    }
    let (key, part) = video_ref(&url).ok_or("Unsupported Bilibili link: expected a video (…/video/BV…)")?;
    // The view API answers 412 to browser-like clients without cookies; the page state has the same data.
    let page = http.get_cached(&format!("https://www.bilibili.com/video/{key}/"), &[REFERER])?;
    if page.status == 404 {
        return Err("This Bilibili video does not exist or was removed".into());
    }
    let state = Regex::new(r"window\.__INITIAL_STATE__\s*=\s*(\{.*?\});\(function").unwrap();
    let v: Value = state
        .captures(&page.body)
        .and_then(|c| serde_json::from_str::<Value>(&c[1]).ok())
        .map(|s| s["videoData"].clone())
        .filter(|v| v.is_object())
        .ok_or("Bilibili page had no video data (removed, region-locked or a bot check)")?;
    let bvid = v["bvid"].as_str().ok_or("Bilibili gave no video id")?.to_string();
    let pages = v["pages"].as_array().cloned().unwrap_or_default();
    if pages.len() > 1 && part.is_none() {
        return Ok(Extracted::Playlist(Playlist {
            id: bvid.clone(),
            title: v["title"].as_str().unwrap_or(&bvid).to_string(),
            extractor: NAME.into(),
            entries: pages
                .iter()
                .map(|p| PlaylistEntry {
                    url: format!("https://www.bilibili.com/video/{bvid}?p={}", p["page"].as_u64().unwrap_or(1)),
                    title: p["part"].as_str().map(str::to_string),
                    // Parts share the video's cover image.
                    thumbnail: v["pic"].as_str().map(str::to_string),
                    duration: p["duration"].as_u64(),
                    kind: Some("video".into()),
                })
                .collect(),
            thumbnail: v["pic"].as_str().map(str::to_string),
        }));
    }
    let n = part.unwrap_or(1);
    let page = pages.iter().find(|p| p["page"].as_u64() == Some(n as u64)).or(pages.first()).ok_or("This Bilibili video has no parts")?;
    let cid = page["cid"].as_u64().or(v["cid"].as_u64()).ok_or("Bilibili gave no stream id")?;
    let play = api(http, &format!("https://api.bilibili.com/x/player/playurl?bvid={bvid}&cid={cid}&fnval=4048&fourk=1&try_look=1"))?;
    let formats = formats(&play);
    if formats.is_empty() {
        return Err("Bilibili offered no stream for this video (it may need a login or a paid membership)".into());
    }
    let title = v["title"].as_str().unwrap_or(&bvid).to_string();
    Ok(Extracted::Media(Media {
        id: if pages.len() > 1 { format!("{bvid}_p{n}") } else { bvid.clone() },
        title: match page["part"].as_str() {
            Some(p) if pages.len() > 1 => format!("{title} p{n:02} {p}"),
            _ => title,
        },
        uploader: v.pointer("/owner/name").and_then(Value::as_str).map(str::to_string),
        duration: page["duration"].as_u64().or(v["duration"].as_u64()),
        extractor: NAME.into(),
        webpage_url: format!("https://www.bilibili.com/video/{bvid}{}", if pages.len() > 1 { format!("?p={n}") } else { String::new() }),
        thumbnail: v["pic"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn formats(play: &Value) -> Vec<Format> {
    let dash = &play["dash"];
    let audios = dash["audio"].as_array().into_iter().flatten().chain(dash.pointer("/dolby/audio").and_then(Value::as_array).into_iter().flatten()).chain(dash.pointer("/flac/audio").into_iter().filter(|a| a.is_object()));
    let mut out: Vec<Format> = Vec::new();
    let mut push = |s: &Value, video: bool| {
        let Some(u) = s["baseUrl"].as_str().or(s["base_url"].as_str()) else { return };
        let codecs = s["codecs"].as_str().unwrap_or("").to_string();
        out.push(Format {
            id: format!("{}-{}", s["id"], if video { codecs.split('.').next().unwrap_or("") } else { "audio" }),
            url: u.to_string(),
            protocol: Protocol::Https,
            ext: if video { "mp4".into() } else { "m4a".into() },
            vcodec: video.then(|| codecs.clone()),
            acodec: (!video).then(|| codecs.clone()),
            height: s["height"].as_u64().map(|h| h as u32),
            fps: s["frameRate"].as_str().and_then(|f| f.parse::<f64>().ok()).map(|f| f.round() as u32),
            bitrate: s["bandwidth"].as_u64(),
            filesize: s["size"].as_u64().filter(|&n| n > 0),
            language: None,
            preferred: true,
            animated_gif: false,
            headers: vec![(REFERER.0.into(), REFERER.1.into())],
        });
    };
    for a in audios {
        push(a, false);
    }
    for v in dash["video"].as_array().into_iter().flatten() {
        push(v, true);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn refs() {
        assert_eq!(super::video_ref("https://www.bilibili.com/video/BV13x41117TL"), Some(("BV13x41117TL".into(), None)));
        assert_eq!(super::video_ref("http://www.bilibili.com/video/av1074402/"), Some(("av1074402".into(), None)));
        assert_eq!(super::video_ref("https://www.bilibili.com/video/BV1bK411W797?p=3"), Some(("BV1bK411W797".into(), Some(3))));
        assert_eq!(super::video_ref("https://b23.tv/abc"), None);
        assert_eq!(super::video_ref("https://www.bilibili.com/festival/bh3-7th?bvid=BV1tr4y1f7p2&"), Some(("BV1tr4y1f7p2".into(), None)));
    }
}
