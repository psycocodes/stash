//! Rumble videos: watch pages (`rumble.com/v<id>-<slug>.html`) and embeds (`rumble.com/embed/v<id>/`).
//! A watch page's id is not the embed id, so the oEmbed endpoint gives the embed id from its iframe.
//! The player's data call (`embedJS`) then lists the MP4 and WebM renditions by height and the HLS
//! master (`auto`). Live streams return the HLS master only, and the engine records that playlist
//! from its live edge. Rumble's `tar` entries are not plain files (unverified), so they are skipped.
//!
//! Independent implementation; yt-dlp's `rumble.py` (Unlicense) was read for the endpoints.
//! Verified live on 2026-12-15 with public videos and no sign-in: the oEmbed call for
//! `rumble.com/v7jxd7y-tennessees-going-armed-gun-law-just-got-struck-down.html` gave embed `v7hr0ag`;
//! `embedJS/u3/?request=video&ver=2&v=v7hr0ag` gave that title, duration 873 and an HLS master whose
//! variant playlist was served (`hls-vod/WwoGfub1Kx4/playlist.m3u8`). The 31 s upload `v7fkncy` listed
//! 360p/480p/720p MP4s, and the 360p file answered 206 with an `ftyp` header. The live stream `v7hrzmo`
//! (`live: 2`) gave a DVR HLS master. UNVERIFIED: segment downloads for those playlists, and the
//! engine's handling of the live playlist. The embed id needs its `v` prefix: without it, embedJS
//! returned unrelated videos.

use super::{file_format, hls_format};

/// Rumble's Cloudflare refuses a browser User-Agent from a non-browser TLS client (403 four times in
/// five on 2026-12-15) and accepts a plain tool name.
const UA: (&str, &str) = ("User-Agent", "download-engine/0.1");
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "rumble";

const OEMBED: &str = "https://rumble.com/api/Media/oembed.json";
const PLAYER_DATA: &str = "https://rumble.com/embedJS/u3/";

static WATCH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(v[0-9a-z]+)(?:-[^/]*)?\.html$").unwrap());
static EMBED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/embed/(v[0-9a-z]+)/?$").unwrap());
static EMBED_IN_HTML: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"embed/(v[0-9a-z]+)").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "rumble.com" | "www.rumble.com")
}

/// The id in the link and whether it is a watch page (`true`) or an embed (`false`).
fn page_id(url: &str) -> Option<(String, bool)> {
    let u = url::Url::parse(url).ok()?;
    let path = u.path();
    if let Some(c) = EMBED.captures(path) {
        return Some((c[1].to_string(), false));
    }
    WATCH.captures(path).map(|c| (c[1].to_string(), true))
}

/// The embed id behind a watch page, from the iframe that oEmbed returns for the page.
fn embed_id(http: &Http, url: &str) -> Result<String, String> {
    let api = url::Url::parse_with_params(OEMBED, &[("url", url)]).map_err(|_| "Not a Rumble link".to_string())?;
    let oembed = http.get_json(api.as_str(), &[UA]).map_err(|e| format!("This Rumble video could not be found: {e}"))?;
    oembed["html"]
        .as_str()
        .and_then(|h| EMBED_IN_HTML.captures(h))
        .map(|c| c[1].to_string())
        .ok_or_else(|| "This Rumble video has no embed".to_string())
}

/// One rendition, or a map of them keyed by height (`{"360": {url, meta}}`), for an MP4 or WebM group.
fn renditions(ext: &str, group: &Value) -> Vec<Format> {
    let entries: Vec<(&str, &Value)> = if group["url"].is_string() {
        vec![("", group)]
    } else {
        group.as_object().map(|m| m.iter().map(|(k, v)| (k.as_str(), v)).collect()).unwrap_or_default()
    };
    entries
        .into_iter()
        .filter_map(|(key, r)| {
            let url = r["url"].as_str()?;
            let height = key.parse::<u32>().ok().or_else(|| r["meta"]["h"].as_u64().and_then(|h| u32::try_from(h).ok())).filter(|&h| h > 0);
            let mut f = file_format(&format!("{ext}-{}", height.unwrap_or(0)), url, ext);
            f.height = height;
            f.bitrate = r["meta"]["bitrate"].as_u64().map(|kbps| kbps * 1000);
            f.filesize = r["meta"]["size"].as_u64();
            Some(f)
        })
        .collect()
}

/// Progressive MP4/WebM renditions and the HLS master. Live streams have only the HLS master.
fn stream_formats(d: &Value) -> Vec<Format> {
    let live = d["live"].as_u64().unwrap_or(0) != 0;
    let ua = if d["ua"].is_object() { &d["ua"] } else { &d["u"] };
    let mut out = Vec::new();
    if !live {
        for ext in ["mp4", "webm"] {
            out.extend(renditions(ext, &ua[ext]));
        }
    }
    if let Some(hls) = ua["hls"]["auto"]["url"].as_str().or(ua["hls"]["url"].as_str()) {
        out.push(hls_format(hls));
    }
    out
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, watch) = page_id(url).ok_or("Unsupported Rumble link: expected a video (rumble.com/v<id>-<slug>.html or rumble.com/embed/v<id>/)")?;
    let embed = if watch { embed_id(http, url)? } else { id.clone() };
    let d = http
        .get_json(&format!("{PLAYER_DATA}?request=video&ver=2&v={embed}"), &[UA])
        .map_err(|e| format!("This Rumble video could not be loaded: {e}"))?;
    if d["title"].is_null() {
        return Err("This Rumble video was not found".into());
    }
    // The player data names the watch page it belongs to; a different one means Rumble answered for another video.
    if let Some(l) = d["l"].as_str() {
        if watch && l.trim_start_matches('/').split(['-', '.']).next() != Some(id.as_str()) {
            return Err("Rumble answered with a different video for this link; try again".into());
        }
    }
    if d["live_placeholder"].as_bool().unwrap_or(false) {
        return Err("This Rumble live stream has not started yet".into());
    }
    let formats = stream_formats(&d);
    if formats.is_empty() {
        return Err("This Rumble video has no playable stream".into());
    }
    Ok(Extracted::Media(Media {
        id: embed,
        title: ytdlp_utils::unescape_html(d["title"].as_str().unwrap_or("Rumble video")).trim().to_string(),
        uploader: d["author"]["name"].as_str().map(str::to_string),
        duration: d["duration"].as_u64().filter(|&s| s > 0),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: d["i"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{page_id, stream_formats};
    use crate::model::Protocol;
    use serde_json::json;

    #[test]
    fn links() {
        assert_eq!(page_id("https://rumble.com/v7jxd7y-tennessees-going-armed-gun-law-just-got-struck-down.html"), Some(("v7jxd7y".to_string(), true)));
        assert_eq!(page_id("https://rumble.com/v7jyck6-james-comey-gets-away-with-it...-again-episode-429-121526-vince.html"), Some(("v7jyck6".to_string(), true)));
        assert_eq!(page_id("https://www.rumble.com/embed/v7hr0ag/"), Some(("v7hr0ag".to_string(), false)));
        assert_eq!(page_id("https://rumble.com/c/GunsNGadgets"), None);
        assert_eq!(page_id("https://rumble.com/user/someone/"), None);
    }

    #[test]
    fn renditions_and_hls() {
        let d = json!({"live": 0, "ua": {
            "mp4": {"360": {"url": "https://c/a.mp4", "meta": {"bitrate": 644, "size": 2517541, "w": 640, "h": 360}}},
            "hls": {"auto": {"url": "https://rumble.com/hls-vod/x/playlist.m3u8"}},
            "tar": {"360": {"url": "https://c/a.tar", "meta": {}}}
        }});
        let f = stream_formats(&d);
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].id.as_str(), f[0].height, f[0].bitrate, f[0].filesize), ("mp4-360", Some(360), Some(644_000), Some(2_517_541)));
        assert_eq!(f[1].protocol, Protocol::Hls);
    }

    #[test]
    fn live_is_hls_only() {
        let d = json!({"live": 2, "ua": {"mp4": {"url": "https://c/x.mp4"}, "hls": {"auto": {"url": "https://rumble.com/live-hls-dvr/x/playlist.m3u8"}}}});
        let f = stream_formats(&d);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].protocol, Protocol::Hls);
    }
}
