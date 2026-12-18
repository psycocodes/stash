//! Bunny Stream videos (`iframe.mediadelivery.net/embed/<library>/<guid>`, `/play/…`,
//! `player.mediadelivery.net`, `video.bunnycdn.com`). The embed page is fetched with a Referer
//! (any Referer is accepted unless the library restricts hotlinking) and the page's own player
//! markup gives the HLS playlist, the poster and the title; the `original` upload is added when
//! the CDN answers for it and no height cap is set. `?token=&expires=` of a token-authenticated link are forwarded.
//! Not handled: MediaCage-protected streams (activation + ping calls), which are refused.
//!
//! Independent implementation; yt-dlp's `bunnycdn.py` (Unlicense) was read for the embed page
//! fields and the `originalUrl` check. Verified live on 2026-12-16 (see `SITES`).

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "bunnycdn";

const REFERER: &str = "https://iframe.mediadelivery.net/";

static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:embed|play)/(\d+)/([\da-f-]+)/?$").unwrap());
static IFRAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<iframe[^>]+src=["'](?:https?:)?//(?:iframe|player)\.mediadelivery\.net/(?:embed|play)/(\d+)/([\da-f-]+)([^"']*)"#).unwrap()
});
static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
static PLYR_CONFIG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)data-plyr-config=(?:'([^']*)'|"([^"]*)")"#).unwrap());
static POSTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"data-poster=["']([^"']+)"#).unwrap());
static SOURCE_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<source[^>]+\bsrc=["']([^"']+\.m3u8[^"']*)"#).unwrap());
static ORIGINAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:var|const|let)\s+originalUrl\s*=\s*["']([^"']+)["']"#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "iframe.mediadelivery.net" | "player.mediadelivery.net" | "video.bunnycdn.com")
}

/// Canonical embed URLs (token and expiry kept) for the Bunny Stream iframes on a page.
pub fn find_embeds(html: &str) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    for c in IFRAME.captures_iter(html) {
        let query = url::Url::parse(&format!("https://x/?{}", c[3].trim_start_matches('?').replace("&amp;", "&"))).ok();
        let keep: Vec<(String, String)> = query
            .iter()
            .flat_map(|u| u.query_pairs())
            .filter(|(k, _)| k == "token" || k == "expires")
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        let mut u = url::Url::parse(&format!("https://iframe.mediadelivery.net/embed/{}/{}", &c[1], &c[2])).unwrap();
        if !keep.is_empty() {
            u.query_pairs_mut().extend_pairs(keep);
        }
        let u = u.to_string();
        if !urls.contains(&u) {
            urls.push(u);
        }
    }
    urls
}

/// Query parameters of a token-authenticated link.
type Auth = Vec<(String, String)>;

fn video_ref(url: &str) -> Option<(String, String, Auth)> {
    let u = url::Url::parse(url).ok()?;
    if !matches(u.host_str()?) {
        return None;
    }
    let c = PATH.captures(u.path())?;
    let auth = u.query_pairs().filter(|(k, _)| k == "token" || k == "expires").map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    Some((c[1].to_string(), c[2].to_string(), auth))
}

/// What the embed page says about the video.
#[derive(Debug, PartialEq)]
struct Page {
    title: Option<String>,
    poster: Option<String>,
    playlist: Option<String>,
    original: Option<String>,
    /// MediaCage streams need activation and ping calls this extractor does not make.
    protected: bool,
}

fn parse_page(html: &str) -> Result<Page, String> {
    let html_title = TITLE.captures(html).map(|c| ytdlp_utils::clean_html(&c[1]));
    match html_title.as_deref() {
        Some("403") => return Err("This Bunny video is inaccessible: a Referer or a token may be required".into()),
        Some("404") => return Err("This Bunny video does not exist".into()),
        _ => {}
    }
    let plyr_title = PLYR_CONFIG
        .captures(html)
        .and_then(|c| serde_json::from_str::<serde_json::Value>(&ytdlp_utils::unescape_html(c.get(1).or(c.get(2))?.as_str())).ok())
        .and_then(|v| v["title"].as_str().map(str::to_string));
    Ok(Page {
        title: plyr_title.or(html_title).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()),
        poster: POSTER.captures(html).map(|c| ytdlp_utils::unescape_html(&c[1])),
        playlist: SOURCE_TAG.captures(html).map(|c| ytdlp_utils::unescape_html(&c[1])),
        original: ORIGINAL.captures(html).map(|c| ytdlp_utils::unescape_html(&c[1])),
        protected: html.contains("/activate") && html.contains("/ping"),
    })
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let (library, id, auth) = video_ref(url).ok_or_else(|| format!("Unsupported Bunny link: {url}. Use iframe.mediadelivery.net/embed/<library>/<video>"))?;
    let mut embed = url::Url::parse(&format!("https://iframe.mediadelivery.net/embed/{library}/{id}")).map_err(|e| e.to_string())?;
    if !auth.is_empty() {
        embed.query_pairs_mut().extend_pairs(auth);
    }
    let page = http.get(embed.as_str(), &[("Referer", REFERER)])?;
    if page.status >= 400 {
        return Err(format!("Bunny answered HTTP {} for this video", page.status));
    }
    let p = parse_page(&page.body)?;
    let headers = vec![("Referer".to_string(), embed.to_string())];
    let mut formats: Vec<Format> = Vec::new();
    if let Some(playlist) = p.playlist.as_deref().filter(|u| u.starts_with("https://")) {
        formats.push(Format { headers: headers.clone(), ..hls_format(playlist) });
    }
    // The upload as sent; only offered when the CDN answers for it (libraries can switch it off).
    // The upload's height is unknown until it is read, so a height cap goes to the HLS master instead.
    let source = p.original.as_deref().filter(|u| opts.max_height.is_none() && u.starts_with("https://")).and_then(|o| {
        let s = http.open(o, &headers, Some((0, Some(0)))).ok()?;
        (s.status < 400 && !s.content_type.starts_with("text/")).then_some((o, s))
    });
    if let Some((original, s)) = source {
        let mut f = super::file_format("source", original, "mp4");
        f.filesize = s.total.or(s.content_length);
        f.headers = headers.clone();
        formats.push(f);
    }
    if formats.is_empty() {
        return Err(if p.protected {
            "This Bunny video uses MediaCage protection, which is not supported".to_string()
        } else {
            format!("Bunny gave no playable stream for {id}")
        });
    }
    Ok(Extracted::Media(Media {
        title: p.title.unwrap_or_else(|| id.clone()),
        id,
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: p.poster,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{find_embeds, parse_page, video_ref};

    const PAGE: &str = r#"<html><head><title>Fallback</title></head><body>
        <video id="main-video" data-plyr-config='{ "title": "Talk &amp; Demo.mp4" }' data-poster="https://vz-x.b-cdn.net/g/thumbnail.jpg">
        <source type="application/vnd.apple.mpegURL" src="https://vz-x.b-cdn.net/g/playlist.m3u8"></video>
        <script>var originalUrl = 'https://vz-x.b-cdn.net/g/original'</script></body></html>"#;

    #[test]
    fn page_fields() {
        let p = parse_page(PAGE).unwrap();
        assert_eq!(p.title.as_deref(), Some("Talk & Demo.mp4"));
        assert_eq!(p.playlist.as_deref(), Some("https://vz-x.b-cdn.net/g/playlist.m3u8"));
        assert_eq!(p.original.as_deref(), Some("https://vz-x.b-cdn.net/g/original"));
        assert_eq!(p.poster.as_deref(), Some("https://vz-x.b-cdn.net/g/thumbnail.jpg"));
        assert!(!p.protected);
        assert!(parse_page("<title>403</title>").unwrap_err().contains("inaccessible"));
        assert!(parse_page("<title>404</title>").unwrap_err().contains("does not exist"));
    }

    #[test]
    fn links() {
        let (lib, id, auth) = video_ref("https://iframe.mediadelivery.net/play/136145/32e34c4b-0d72-437c-9abb-05e67657da34?token=t&expires=9").unwrap();
        assert_eq!((lib.as_str(), id.as_str()), ("136145", "32e34c4b-0d72-437c-9abb-05e67657da34"));
        assert_eq!(auth, vec![("token".to_string(), "t".to_string()), ("expires".to_string(), "9".to_string())]);
        assert!(video_ref("https://video.bunnycdn.com/embed/1/ab-cd").is_some());
        assert!(video_ref("https://bunny.net/stream/").is_none());
    }

    #[test]
    fn embeds() {
        let html = r#"<iframe src="https://iframe.mediadelivery.net/embed/113933/e73edec1-e381-4c8b-ae73-717a140e0924?autoplay=false&amp;token=abc&amp;expires=1" loading="lazy"></iframe>
            <iframe src="https://player.mediadelivery.net/embed/519128/875880a9-bcc2-4038-9e05-e5024bba9b70"></iframe>"#;
        assert_eq!(
            find_embeds(html),
            vec![
                "https://iframe.mediadelivery.net/embed/113933/e73edec1-e381-4c8b-ae73-717a140e0924?token=abc&expires=1",
                "https://iframe.mediadelivery.net/embed/519128/875880a9-bcc2-4038-9e05-e5024bba9b70",
            ]
        );
    }
}
