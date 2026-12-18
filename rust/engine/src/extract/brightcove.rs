//! Brightcove player links (`players.brightcove.net/<account>/<player>_<embed>/index.html?videoId=<id>`,
//! and `videoId=ref:<refid>`). The player's public script carries a policy key; the playback API
//! answers the video's metadata and sources to that key. Sources with `key_systems` are DRM and are
//! skipped; a video left with only DRM or DASH fails. Playlists and live streams are not supported.
//!
//! Independent implementation; yt-dlp's `brightcove.py` (Unlicense) was read for the endpoints and
//! the policy-key step. Yt-dlp also tries the player's `config.json` and a `catalog(...)` call for
//! the key; this file reads only `policyKey:"..."` from `index.min.js`.
//! Verified live on 2026-12-15: `index.min.js` of `1752604059001/S13cJdUBz_default` holds the key,
//! and `edge.api.brightcove.com/playback/v1/accounts/1752604059001/videos/5701202551001` answered
//! with its HLS and DASH sources (no MP4) and `text_tracks`. Not verified: an MP4 source, a caption
//! track with `kind: captions`, a DRM refusal, and a `ref:` id.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Protocol, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "brightcove";

pub fn matches(host: &str) -> bool {
    host == "players.brightcove.net"
}

static POLICY_KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"policyKey\s*:\s*"([^"]+)""#).unwrap());
static VIDEO_JS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<video-js\b[^>]*>").unwrap());
static IFRAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<iframe[^>]*\ssrc=["']((?:https?:)?//players\.brightcove\.net/[^"']+)["']"#).unwrap());

/// Path and query values go into the API URL, so only plain id characters pass (`ref:` ids included).
fn plain(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':'))
}

/// `(account, player, embed, video)` from a player URL.
fn parse_url(url: &str) -> Option<(String, String, String, String)> {
    let u = url::Url::parse(url).ok()?;
    let (account, player_embed) = match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        [account, pe] | [account, pe, "index.html"] => (*account, *pe),
        _ => return None,
    };
    let (player, embed) = player_embed.rsplit_once('_')?;
    let video = u.query_pairs().find(|(k, _)| k == "videoId")?.1.into_owned();
    let ok = account.bytes().all(|b| b.is_ascii_digit()) && !account.is_empty() && plain(player) && plain(embed) && plain(&video);
    ok.then(|| (account.to_string(), player.to_string(), embed.to_string(), video))
}

/// The policy key the player script embeds.
fn policy_key(js: &str) -> Option<String> {
    POLICY_KEY.captures(js).map(|c| c[1].to_string())
}

/// The Brightcove player URL a page embeds: a players.brightcove.net iframe, or a `<video-js>` tag
/// with `data-account`, `data-player` and `data-video-id` (`data-embed` defaults to `default`).
/// Brightcove players embedded in a page, for the generic extractor.
pub fn find_embeds(html: &str) -> Vec<String> {
    embed_url(html).into_iter().collect()
}

pub fn embed_url(html: &str) -> Option<String> {
    if let Some(c) = IFRAME.captures(html) {
        let src = c[1].replace("&amp;", "&");
        let url = if src.starts_with("//") { format!("https:{src}") } else { src };
        return parse_url(&url).map(|_| url);
    }
    let tag = VIDEO_JS.find(html)?.as_str();
    let account = attr(tag, "data-account")?;
    let player = attr(tag, "data-player")?;
    let video = attr(tag, "data-video-id")?;
    let embed = attr(tag, "data-embed").unwrap_or_else(|| "default".into());
    let url = format!("https://players.brightcove.net/{account}/{player}_{embed}/index.html?videoId={video}");
    parse_url(&url).map(|_| url)
}

fn attr(tag: &str, name: &str) -> Option<String> {
    Regex::new(&format!(r#"{name}=["']([^"']*)["']"#)).ok()?.captures(tag).map(|c| c[1].to_string())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (account, player, embed, video) = parse_url(url)
        .ok_or("Unsupported Brightcove link: expected players.brightcove.net/<account>/<player>_<embed>/index.html?videoId=<id>")?;
    let script = http.get(&format!("https://players.brightcove.net/{account}/{player}_{embed}/index.min.js"), &[])?;
    let pk = policy_key(&script.body).ok_or("Could not find the Brightcove player's policy key")?;
    let accept = format!("application/json;pk={pk}");
    let api = http.get(
        &format!("https://edge.api.brightcove.com/playback/v1/accounts/{account}/videos/{video}"),
        &[("Accept", accept.as_str())],
    )?;
    match api.status {
        200 => {}
        404 => return Err("This Brightcove video was not found".into()),
        401 | 403 => return Err("Brightcove refused this video to the public player".into()),
        s => return Err(format!("Brightcove answered HTTP {s} for this video")),
    }
    let v: Value = serde_json::from_str(&api.body).map_err(|_| "Brightcove sent an unreadable video record".to_string())?;

    // DRM sources carry `key_systems`; they are skipped, and the video fails only if nothing else is left.
    let sources = v["sources"].as_array().map(Vec::as_slice).unwrap_or_default();
    let drm = sources.iter().any(|s| !s["key_systems"].is_null());
    let mut streams: Vec<(&Value, &str)> =
        sources.iter().filter(|s| s["key_systems"].is_null()).filter_map(|s| Some((s, s["src"].as_str()?))).collect();
    if streams.iter().any(|(_, src)| src.starts_with("https://")) {
        streams.retain(|(_, src)| src.starts_with("https://"));
    }
    let mut formats: Vec<Format> = Vec::new();
    for (s, src) in streams {
        match s["type"].as_str() {
            Some("application/x-mpegURL") if !formats.iter().any(|f| f.protocol == Protocol::Hls) => formats.push(hls_format(src)),
            Some("video/mp4") => {
                let height = s["height"].as_u64().and_then(|h| u32::try_from(h).ok());
                let id = height.map_or_else(|| "mp4".to_string(), |h| format!("mp4-{h}"));
                formats.push(Format {
                    height,
                    bitrate: s["avg_bitrate"].as_u64(),
                    filesize: s["size"].as_u64(),
                    ..file_format(&id, src, "mp4")
                });
            }
            _ => {} // DASH and other types: the engine has no DASH downloader.
        }
    }
    if formats.is_empty() {
        return Err(if drm {
            "This Brightcove video is DRM-protected (Widevine, FairPlay or PlayReady); it cannot be downloaded".into()
        } else {
            "This Brightcove video has no stream this app can download (DASH only or unsupported)".into()
        });
    }

    let subtitles = v["text_tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| matches!(t["kind"].as_str(), Some("captions" | "subtitles")))
        .filter_map(|t| {
            let url = t["src"].as_str()?.to_string();
            let lang = t["srclang"].as_str().or(t["label"].as_str()).unwrap_or("en").to_lowercase();
            let name = t["label"].as_str().unwrap_or(&lang).to_string();
            Some(Subtitle { lang, name, url, ext: "vtt".into(), auto: false })
        })
        .collect();

    Ok(Extracted::Media(Media {
        id: v["id"].as_str().unwrap_or(&video).to_string(),
        title: v["name"].as_str().unwrap_or("Brightcove video").trim().to_string(),
        uploader: None,
        duration: v["duration"].as_u64().map(|ms| ms / 1000),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: v["poster"].as_str().map(str::to_string),
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{embed_url, parse_url};

    fn parts(url: &str) -> Option<(String, String, String, String)> {
        parse_url(url)
    }

    #[test]
    fn player_urls() {
        let (a, p, e, v) = parts("https://players.brightcove.net/1752604059001/S13cJdUBz_default/index.html?videoId=5701202551001").unwrap();
        assert_eq!((a.as_str(), p.as_str(), e.as_str(), v.as_str()), ("1752604059001", "S13cJdUBz", "default", "5701202551001"));
        let (_, p, e, v) = parts("http://players.brightcove.net/710858724001/default_default/index.html?videoId=ref:event-stream-356").unwrap();
        assert_eq!((p.as_str(), e.as_str(), v.as_str()), ("default", "default", "ref:event-stream-356"));
    }

    #[test]
    fn rejects_other_shapes() {
        assert_eq!(parts("https://players.brightcove.net/1752604059001/S13cJdUBz_default/index.html?playlistId=5718313430001"), None);
        assert_eq!(parts("https://players.brightcove.net/abc/S13cJdUBz_default/index.html?videoId=1"), None);
        assert_eq!(parts("https://players.brightcove.net/1752604059001/S13cJdUBz_default/index.html?videoId=../../x"), None);
        assert_eq!(parts("https://players.brightcove.net/1752604059001/S13cJdUBz/index.html?videoId=1"), None);
    }

    #[test]
    fn finds_embeds_in_pages() {
        let iframe = r#"<p><iframe src="//players.brightcove.net/1752604059001/S13cJdUBz_default/index.html?videoId=5701202551001&amp;x=1" allowfullscreen></iframe>"#;
        assert_eq!(
            embed_url(iframe).as_deref(),
            Some("https://players.brightcove.net/1752604059001/S13cJdUBz_default/index.html?videoId=5701202551001&x=1")
        );
        let videojs = r#"<video-js data-account="1752604059001" data-player="S13cJdUBz" data-video-id="5701202551001" controls></video-js>"#;
        assert_eq!(
            embed_url(videojs).as_deref(),
            Some("https://players.brightcove.net/1752604059001/S13cJdUBz_default/index.html?videoId=5701202551001")
        );
        assert_eq!(embed_url("<p>no video here</p>"), None);
    }
}
