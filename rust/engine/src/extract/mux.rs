//! Mux videos by playback id: the public HLS manifest `stream.mux.com/<id>.m3u8`. Accepts
//! `stream.new/v/<id>[/embed]` and `player.mux.com/<id>`; a signed playback token (`?playback-token=`)
//! is passed on as the manifest's `token` parameter. Pages that embed `<mux-player>` / `<mux-video>`
//! elements or a `player.mux.com` iframe are found by the generic extractor.
//! The title is the playback id (the manifest carries none).
//!
//! Independent implementation; yt-dlp's `mux.py` (Unlicense) was read for the hosts, the manifest
//! URL and the embed patterns. Verified live on 2026-12-16 (see `SITES`).

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "mux";

/// `/v/<id>[/embed]` on stream.new, `/<id>` on player.mux.com.
static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:v/)?([A-Za-z0-9-]+)(?:/embed)?/?$").unwrap());
static IFRAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<iframe\b[^>]+\bsrc=["'](?:https?:)?//(?:stream\.new/v|player\.mux\.com)/([A-Za-z0-9-]+)([^"']*)"#).unwrap());
static PLAYER_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<mux-(?:player|video)\b[^>]*>").unwrap());
static ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)([\w:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "stream.new" | "player.mux.com")
}

/// Canonical `player.mux.com/<id>[?playback-token=…]` URLs for the Mux players on a page.
pub fn find_embeds(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    let mut push = |id: &str, token: Option<String>| {
        let mut u = format!("https://player.mux.com/{id}");
        if let Some(t) = token.filter(|t| !t.is_empty()) {
            u.push_str(&format!("?playback-token={t}"));
        }
        if !urls.contains(&u) {
            urls.push(u);
        }
    };
    for c in IFRAME.captures_iter(html) {
        let token = url::Url::parse(&format!("https://x/?{}", c[2].trim_start_matches('?').replace("&amp;", "&")))
            .ok()
            .and_then(|u| u.query_pairs().find(|(k, _)| k == "playback-token").map(|(_, v)| v.into_owned()));
        push(&c[1], token);
    }
    for tag in PLAYER_TAG.find_iter(html) {
        let attr = |name: &str| {
            ATTR.captures_iter(tag.as_str())
                .find(|c| c[1].eq_ignore_ascii_case(name))
                .map(|c| ytdlp_utils::unescape_html(c.get(2).or(c.get(3)).map_or("", |m| m.as_str())))
        };
        let Some(playback) = attr("playback-id") else { continue };
        let (id, query) = playback.split_once('?').unwrap_or((&playback, ""));
        let token = attr("playback-token")
            .or_else(|| url::Url::parse(&format!("https://x/?{query}")).ok().and_then(|u| u.query_pairs().find(|(k, _)| k == "token").map(|(_, v)| v.into_owned())));
        if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            push(id, token);
        }
    }
    urls
}

/// The playback id and the playback token, if the link carries one.
fn video_ref(url: &str) -> Option<(String, Option<String>)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?;
    let c = PATH.captures(u.path()).filter(|_| matches(host))?;
    // `/v/` is the stream.new form; player.mux.com takes the bare id.
    if u.path().starts_with("/v/") != (host == "stream.new") {
        return None;
    }
    let token = u.query_pairs().find(|(k, _)| k == "playback-token").map(|(_, v)| v.into_owned());
    Some((c[1].to_string(), token))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, token) = video_ref(url).ok_or_else(|| format!("Unsupported Mux link: {url}. Use stream.new/v/<id> or player.mux.com/<id>"))?;
    let mut manifest = url::Url::parse(&format!("https://stream.mux.com/{id}.m3u8")).map_err(|e| e.to_string())?;
    if let Some(t) = &token {
        manifest.query_pairs_mut().append_pair("token", t);
    }
    let page = http.get(manifest.as_str(), &[])?;
    if page.status >= 400 || !page.body.starts_with("#EXTM3U") {
        return Err(format!("Mux has no public video {id} (private, signed-only or deleted; HTTP {})", page.status));
    }
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: id.clone(),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: None,
        formats: vec![hls_format(manifest.as_str())],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{find_embeds, video_ref};

    #[test]
    fn links() {
        let id = "OCtRWZiZqKvLbnZ32WSEYiGNvHdAmB01j";
        assert_eq!(video_ref(&format!("https://stream.new/v/{id}/embed")), Some((id.into(), None)));
        assert_eq!(video_ref(&format!("https://stream.new/v/{id}")), Some((id.into(), None)));
        assert_eq!(video_ref(&format!("https://player.mux.com/{id}?playback-token=abc.def")), Some((id.into(), Some("abc.def".into()))));
        assert_eq!(video_ref("https://stream.new/about"), None);
        assert_eq!(video_ref("https://player.mux.com/v/x/y"), None);
    }

    #[test]
    fn embeds() {
        let html = r#"<iframe src="https://player.mux.com/AbC-1?metadata-video-title=T&amp;playback-token=tok" allow="autoplay"></iframe>
            <iframe src="//stream.new/v/Zed9/embed"></iframe>
            <mux-player playback-id="Pid2?token=t2" metadata-video-title="x"></mux-player>
            <mux-video playback-id='Pid3' playback-token='t3'></mux-video><mux-player stream-type="on-demand"></mux-player>"#;
        assert_eq!(
            find_embeds(html),
            vec![
                "https://player.mux.com/AbC-1?playback-token=tok",
                "https://player.mux.com/Zed9",
                "https://player.mux.com/Pid2?playback-token=t2",
                "https://player.mux.com/Pid3?playback-token=t3",
            ]
        );
    }
}
