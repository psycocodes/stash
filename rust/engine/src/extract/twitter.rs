//! X / Twitter public posts through the public syndication endpoint (no login).
//!
//! Independent implementation; yt-dlp's `twitter.py` (Unlicense) was read for the endpoint and
//! token formula. Verified live on 2026-12-15 with a public video post. Protected, NSFW-gated
//! and some broadcast posts need login, which v1 does not offer.

use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "x";

static DIMENSIONS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/(\d+)x(\d+)/").unwrap());

pub fn matches(host: &str) -> bool {
    let h = host.trim_start_matches("www.").trim_start_matches("mobile.").trim_start_matches("m.");
    matches!(h, "x.com" | "twitter.com" | "fxtwitter.com" | "vxtwitter.com" | "fixupx.com")
}

/// `(status id, 1-based media index)` from a post URL.
pub fn status_id(url: &str) -> Option<(String, Option<usize>)> {
    let re = Regex::new(r"/status(?:es)?/(\d+)(?:/(?:video|photo)/(\d+))?").unwrap();
    let c = re.captures(url)?;
    Some((c[1].to_string(), c.get(2).and_then(|m| m.as_str().parse().ok())))
}

/// `((id / 1e15) * PI).toString(36).replace(/(0+|\.)/g, '')`, as computed by the X web embed.
pub fn syndication_token(id: &str) -> String {
    let x = id.parse::<f64>().unwrap_or(0.0) / 1e15 * std::f64::consts::PI;
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let (mut ip, mut fp) = (x.trunc() as u64, x.fract());
    let mut int = Vec::new();
    while ip > 0 {
        int.push(D[(ip % 36) as usize]);
        ip /= 36;
    }
    int.reverse();
    let mut s = String::from_utf8(int).unwrap();
    for _ in 0..11 {
        fp *= 36.0;
        let d = fp.trunc() as usize;
        s.push(D[d.min(35)] as char);
        fp -= d as f64;
    }
    s.replace('0', "")
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, index) = status_id(url).ok_or("Unsupported X link: expected a post (…/status/<id>) URL")?;
    let token = syndication_token(&id);
    let data = http.get_json(
        &format!("https://cdn.syndication.twimg.com/tweet-result?id={id}&token={token}&lang=en"),
        &[("User-Agent", "Googlebot")],
    )?;
    if data.as_object().is_none_or(|o| o.is_empty()) {
        return Err("X returned no data: the post may be deleted, protected or age-restricted (login is v2)".into());
    }
    let user = data.pointer("/user/screen_name").and_then(Value::as_str).unwrap_or("x").to_string();
    let text = data["text"].as_str().unwrap_or("").to_string();
    let mut details: Vec<&Value> = data["mediaDetails"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    if details.is_empty() {
        if let Some(q) = data.pointer("/quoted_tweet/mediaDetails").and_then(Value::as_array) {
            details = q.iter().collect();
        }
    }
    if details.is_empty() {
        return Err("This X post has no downloadable media".into());
    }
    if index.is_none() && details.len() > 1 {
        let entries = (1..=details.len())
            .map(|i| PlaylistEntry { url: format!("https://x.com/{user}/status/{id}/video/{i}"), title: None, thumbnail: None, duration: None })
            .collect();
        return Ok(Extracted::Playlist(Playlist { id: id.clone(), title: format!("{user} - {id}"), extractor: NAME.into(), entries, thumbnail: None }));
    }
    let n = index.unwrap_or(1);
    let d = details.get(n - 1).ok_or_else(|| format!("This X post has no media item {n}"))?;
    let mut formats = Vec::new();
    match d["type"].as_str() {
        Some("video") | Some("animated_gif") => {
            for v in d.pointer("/video_info/variants").and_then(Value::as_array).into_iter().flatten() {
                let (Some(u), Some(ct)) = (v["url"].as_str(), v["content_type"].as_str()) else { continue };
                let hls = ct.contains("mpegURL") || u.contains(".m3u8");
                let height = DIMENSIONS.captures(u).and_then(|c| c[2].parse().ok());
                formats.push(Format {
                    id: if hls { "hls".into() } else { format!("mp4-{}", v["bitrate"].as_u64().unwrap_or(0)) },
                    url: u.to_string(),
                    protocol: if hls { Protocol::Hls } else { Protocol::Https },
                    ext: "mp4".into(),
                    vcodec: Some("avc1".into()),
                    acodec: if d["type"] == "animated_gif" { None } else { Some("mp4a".into()) },
                    height,
                    fps: None,
                    bitrate: v["bitrate"].as_u64(),
                    filesize: None,
                    language: None,
                    preferred: true,
                    headers: vec![],
                });
            }
        }
        _ => {
            let u = d["media_url_https"].as_str().ok_or("X photo has no URL")?;
            let ext = u.rsplit('.').next().unwrap_or("jpg").to_string();
            formats.push(Format {
                id: "photo".into(),
                url: format!("{u}?name=orig"),
                protocol: Protocol::Https,
                ext,
                vcodec: None,
                acodec: None,
                height: d.pointer("/original_info/height").and_then(Value::as_u64).map(|h| h as u32),
                fps: None,
                bitrate: None,
                filesize: None,
                language: None,
                preferred: true,
                headers: vec![],
            });
        }
    }
    let title: String = text.split_whitespace().filter(|w| !w.starts_with("https://t.co/")).collect::<Vec<_>>().join(" ");
    let title = if title.is_empty() { format!("{user} {id}") } else { format!("{user} - {}", title.chars().take(80).collect::<String>()) };
    Ok(Extracted::Media(Media {
        id: if n > 1 { format!("{id}_{n}") } else { id.clone() },
        title,
        uploader: Some(user),
        duration: d.pointer("/video_info/duration_millis").and_then(Value::as_u64).map(|ms| ms / 1000),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: d["media_url_https"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_token() {
        assert_eq!(status_id("https://x.com/a/status/1790637656616943991?s=20"), Some(("1790637656616943991".into(), None)));
        assert_eq!(status_id("https://twitter.com/a/status/12/video/2"), Some(("12".into(), Some(2))));
        // Prefix matches the browser's Number.toString(36); the server accepted this token live.
        assert!(syndication_token("1790637656616943991").starts_with("4c9gcitu1v"));
    }
}
