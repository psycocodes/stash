//! Wistia videos by media id, through the embed JSON that Wistia's own player reads
//! (`fast.wistia.net/embed/medias/<id>.json`). Accepts `wistia.com/medias/<id>`,
//! `fast.wistia.net/embed/iframe/<id>` and `fast.wistia.net/embed/medias/<id>`; playlists
//! (`fast.wistia.net/embed/playlists/<id>`) list each media's iframe URL.
//! The embed host wants a Referer (the iframe page) and answers `{"error":true}` for unknown
//! or private ids.
//!
//! Independent implementation; yt-dlp's `wistia.py` (Unlicense) was read for the endpoint,
//! the error and password checks, and the asset rules. Verified live on 2026-12-15 (JSON and
//! iframe page only, no media downloaded). Not handled: the `original` upload (no extension in
//! the JSON), audio-only assets and channels.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Subtitle};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "wistia";

const EMBED: &str = "https://fast.wistia.net/embed";

static PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^/(?:embed/(?:iframe|medias)/|medias/)([a-z0-9]{10})(?:\.json)?$").unwrap());
/// Iframes and meta tags that point at a Wistia embed.
static TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<(?:meta[^>]+?content|(?:iframe|script)[^>]+?src)=["'](?:https?:)?//(?:fast\.)?wistia\.(?:net|com)/embed/(?:iframe|medias)/([a-z0-9]{10})"#).unwrap()
});
/// Wistia's async embed code: `<div class="wistia_embed wistia_async_<id>">`.
static ASYNC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"wistia_async_([a-z0-9]{10})\b").unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "wistia.com" | "www.wistia.com" | "fast.wistia.net" | "fast.wistia.com")
}

/// Canonical iframe URLs (`fast.wistia.net/embed/iframe/<id>`) for the Wistia embeds on a page.
pub fn find_embeds(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for c in TAG.captures_iter(html).chain(ASYNC.captures_iter(html)) {
        let url = format!("{EMBED}/iframe/{}", &c[1]);
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    if !matches(u.host_str()?) {
        return None;
    }
    PATH.captures(u.path()).map(|c| c[1].to_string())
}

fn playlist_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let id = u.path().strip_prefix("/embed/playlists/")?.trim_end_matches(".json");
    (matches(u.host_str()?) && id.len() == 10 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())).then(|| id.to_string())
}

fn playlist(http: &Http, id: &str) -> Result<Extracted, String> {
    let referer = format!("{EMBED}/playlists/{id}");
    let json = http.get_json(&format!("{referer}.json"), &[("Referer", referer.as_str())])?;
    if json["error"].as_bool() == Some(true) || json["error"].is_string() {
        return Err("This Wistia playlist is unavailable or private".into());
    }
    let entries: Vec<PlaylistEntry> = json[0]["medias"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let media = &m["embed_config"]["media"];
            let hashed = media["hashedId"].as_str().filter(|h| h.len() == 10 && h.bytes().all(|b| b.is_ascii_alphanumeric()))?;
            Some(PlaylistEntry { kind: None, url: format!("{EMBED}/iframe/{hashed}"), title: media["name"].as_str().map(str::to_string), thumbnail: None, duration: None })
        })
        .collect();
    if entries.is_empty() {
        return Err("This Wistia playlist has no videos".into());
    }
    Ok(Extracted::Playlist(Playlist { id: id.into(), title: json[0]["name"].as_str().unwrap_or(id).to_string(), extractor: NAME.into(), entries, thumbnail: None }))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    if let Some(id) = playlist_id(url) {
        return playlist(http, &id);
    }
    let id = video_id(url)
        .ok_or_else(|| format!("Unsupported Wistia link: {url}. Use wistia.com/medias/<id> or fast.wistia.net/embed/iframe/<id>"))?;
    let referer = format!("{EMBED}/iframe/{id}");
    let json = http.get_json(&format!("{EMBED}/medias/{id}.json"), &[("Referer", referer.as_str())])?;
    if let Some(msg) = json["error"].as_str() {
        return Err(format!("Wistia says: {msg}"));
    }
    if json["error"].as_bool() == Some(true) {
        return Err("This Wistia video is unavailable or private".into());
    }
    let m = &json["media"];
    if !m.is_object() {
        return Err("Wistia gave no media for this link".into());
    }
    // shortcut: password flag checked the way yt-dlp does, untested on a protected video; such videos are refused, not prompted. Upgrade when a sample exists.
    let protected = ["embed_options", "embedOptions"]
        .iter()
        .any(|k| m.pointer(&format!("/{k}/plugin/passwordProtectedVideo/on")).is_some_and(|v| v.to_string().contains("true")));
    if protected {
        return Err("This Wistia video is password-protected, which is not supported".into());
    }
    // Ready MP4 renditions only: the `_video` types. `original` has no extension and is 1.9 GB in the sample.
    let formats: Vec<Format> = m["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["status"].as_u64().map_or(true, |s| s == 2) && a["type"].as_str().is_some_and(|t| t.ends_with("_video")))
        .filter_map(|a| {
            let mut f = file_format(a["display_name"].as_str().or(a["type"].as_str())?, a["url"].as_str()?, a["ext"].as_str()?);
            f.height = a["height"].as_u64().map(|h| h as u32);
            f.bitrate = a["bitrate"].as_u64().map(|kbps| kbps * 1000);
            f.filesize = a["size"].as_u64();
            Some(f)
        })
        .collect();
    if formats.is_empty() {
        return Err("Wistia has no ready video file for this link".into());
    }
    let thumbnail = m["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|a| a["type"] == "still_image")
        .and_then(|a| a["url"].as_str())
        .map(str::to_string);
    let subtitles = m["captions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let lang = c["language"].as_str().filter(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))?;
            let name = c["languageName"].as_str().unwrap_or(lang).to_string();
            Some(Subtitle { lang: lang.into(), name, url: format!("{EMBED}/captions/{id}.vtt?language={lang}"), ext: "vtt".into(), auto: false })
        })
        .collect();
    let title = m["name"].as_str().map(str::trim).filter(|t| !t.is_empty()).unwrap_or(id.as_str()).to_string();
    Ok(Extracted::Media(Media {
        id,
        title,
        uploader: None,
        duration: m["duration"].as_f64().map(|d| d as u64),
        extractor: NAME.into(),
        webpage_url: referer,
        thumbnail,
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{find_embeds, playlist_id, video_id};

    #[test]
    fn ids() {
        assert_eq!(video_id("https://fast.wistia.net/embed/iframe/a6ndpko1wg").as_deref(), Some("a6ndpko1wg"));
        assert_eq!(video_id("https://wistia.com/medias/a6ndpko1wg").as_deref(), Some("a6ndpko1wg"));
        assert_eq!(video_id("https://fast.wistia.net/embed/medias/a6ndpko1wg.json").as_deref(), Some("a6ndpko1wg"));
        assert_eq!(video_id("https://wistia.com/projects/a6ndpko1wg"), None);
        assert_eq!(video_id("https://example.com/medias/a6ndpko1wg"), None);
    }

    #[test]
    fn embeds() {
        let html = r#"<iframe src="https://fast.wistia.net/embed/iframe/a6ndpko1wg"></iframe><div class="wistia_embed wistia_async_sh7fpupwlt"></div>"#;
        assert_eq!(find_embeds(html), vec!["https://fast.wistia.net/embed/iframe/a6ndpko1wg", "https://fast.wistia.net/embed/iframe/sh7fpupwlt"]);
    }

    #[test]
    fn playlists() {
        assert_eq!(playlist_id("https://fast.wistia.net/embed/playlists/aodt9etokc").as_deref(), Some("aodt9etokc"));
        assert_eq!(playlist_id("https://fast.wistia.net/embed/iframe/aodt9etokc"), None);
    }
}
