//! AcFun videos (`acfun.cn/v/ac<id>`, and `ac<id>_<n>` for a part of a multi-part upload). The page
//! embeds its player state as `window.videoInfo = {…}`; the current video's `ksPlayJson` string
//! lists the HLS renditions, each with a backup URL. Bangumi (`/bangumi/aa…`) and live pages are
//! not supported.
//!
//! Independent implementation; yt-dlp's `acfun.py` (Unlicense) was read for the page keys, the
//! rendition fields and the part-title rule. Checked on 2026-12-15 from captures taken the same
//! day: the page of `ac35457073` (yt-dlp's test) carries `window.videoInfo` with 6 renditions
//! (360p to 1080p60), and its 720p playlist answered with 5-second segments. The renditions' URLs
//! carry signed tokens, so the link is stored, not the media URL.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use serde_json::Value;

pub const NAME: &str = "acfun";

pub fn matches(host: &str) -> bool {
    matches!(host, "acfun.cn" | "www.acfun.cn")
}

/// The video id from `/v/ac<id>`: `35457073`, or `35468952_2` for a part.
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let path: Vec<&str> = u.path_segments()?.collect();
    let id = match path.as_slice() {
        ["v", ac] => ac.strip_prefix("ac")?,
        _ => return None,
    };
    let ok = id.starts_with(|c: char| c.is_ascii_digit()) && id.chars().all(|c| c.is_ascii_digit() || c == '_');
    ok.then(|| id.to_string())
}

/// The object assigned to `window.videoInfo`, read by a streaming decoder so the script after it
/// is ignored.
fn video_info(html: &str) -> Option<Value> {
    let rest = &html[html.find("window.videoInfo")?..];
    let start = rest.find('=')? + 1;
    serde_json::Deserializer::from_str(&rest[start..]).into_iter::<Value>().next()?.ok()
}

fn renditions(info: &Value) -> Result<Vec<Format>, String> {
    let play = info["currentVideoInfo"]["ksPlayJson"].as_str().ok_or("AcFun page has no player data")?;
    let play: Value = serde_json::from_str(play).map_err(|_| "AcFun gave an unreadable player config")?;
    let mut out = Vec::new();
    for rep in play["adaptationSet"].as_array().into_iter().flatten().flat_map(|a| a["representation"].as_array().into_iter().flatten()) {
        let Some(url) = rep["url"].as_str().or(rep["backupUrl"][0].as_str()) else { continue };
        let mut f = hls_format(url);
        f.id = format!("hls-{}", rep["qualityType"].as_str().unwrap_or("auto"));
        f.height = rep["height"].as_u64().map(|h| h as u32);
        f.fps = rep["frameRate"].as_f64().map(|x| x.round() as u32);
        f.bitrate = rep["avgBitrate"].as_u64().map(|k| k * 1000);
        f.headers.push(("Referer".into(), "https://www.acfun.cn/".into()));
        out.push(f);
    }
    Ok(out)
}

/// The title with a part suffix for multi-part uploads: `Title P02 Part title`, as yt-dlp does.
fn title(info: &Value) -> String {
    let base = info["title"].as_str().unwrap_or("AcFun").to_string();
    let list = info["videoList"].as_array().cloned().unwrap_or_default();
    let current = info.pointer("/currentVideoInfo/id");
    if list.len() > 1 {
        if let Some((idx, part)) = list.iter().enumerate().find(|(_, v)| Some(&v["id"]) == current) {
            return format!("{base} P{:02} {}", idx + 1, part["title"].as_str().unwrap_or(""));
        }
    }
    base
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported AcFun link: expected a video (acfun.cn/v/ac<id>)")?;
    let page = http.get(url, &[("Accept", "text/html")])?;
    let info = video_info(&page.body).ok_or("AcFun page has no video data (the video may be removed or need a login)")?;
    let formats = renditions(&info)?;
    if formats.is_empty() {
        return Err("AcFun gave no playable renditions for this video".into());
    }
    Ok(Extracted::Media(Media {
        id,
        title: title(&info),
        uploader: info.pointer("/user/name").and_then(Value::as_str).map(str::to_string),
        duration: info.pointer("/currentVideoInfo/durationMillis").and_then(Value::as_u64).map(|ms| ms / 1000),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: info["coverUrl"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{video_id, video_info};
    use serde_json::json;

    #[test]
    fn ids() {
        assert_eq!(video_id("https://www.acfun.cn/v/ac35457073").as_deref(), Some("35457073"));
        assert_eq!(video_id("https://www.acfun.cn/v/ac35468952_2").as_deref(), Some("35468952_2"));
        assert_eq!(video_id("https://www.acfun.cn/bangumi/aa6002917_36188_1745457"), None);
        assert_eq!(video_id("https://www.acfun.cn/v/35457073"), None);
    }

    #[test]
    fn page_state() {
        let html = "<script>window.videoInfo = {\"title\":\"t\",\"n\":[1,2]};</script><script>x()</script>";
        assert_eq!(video_info(html), Some(json!({"title": "t", "n": [1, 2]})));
        assert_eq!(video_info("<html>no data</html>"), None);
    }
}
