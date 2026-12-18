//! InfoQ presentations and talks (`infoq.com/<lang>/presentations/<slug>`,
//! `infoq.com/presentations/<slug>`) via the page's CloudFront-signed video/audio URLs.
//!
//! InfoQ pages embed an unsigned `<video>`/`og:video` URL that returns HTTP 403 from CloudFront,
//! alongside `P.s` (the video MP4 URL), optional `mp3Form` (`filename` input for an audio MP3
//! under `ress.infoq.com/downloads/mp3downloads/`), and `InfoQConstants.scp`/`scs`/`sck`
//! CloudFront signature query parameters (`Policy`, `Signature`, `Key-Pair-Id`).
//!
//! Independent implementation; yt-dlp's `infoq.py` (Unlicense) was read for the JS variable
//! names, `mp3Form` audio path and `Referer` header, omitting the legacy `rtmpe://` stream.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use std::sync::LazyLock;
use ytdlp_utils::{clean_html, determine_ext, unescape_html};

pub const NAME: &str = "infoq";

const REFERER: &str = "https://www.infoq.com/";

static VIDEO_SRC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"P\.s\s*=\s*'([^']+)'"#).unwrap());
static CF_POLICY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"InfoQConstants\.scp\s*=\s*'([^']+)'"#).unwrap());
static CF_SIG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"InfoQConstants\.scs\s*=\s*'([^']+)'"#).unwrap());
static CF_KEY_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"InfoQConstants\.sck\s*=\s*'([^']+)'"#).unwrap());
static MP3_FORM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<form[^>]+(?:id|name)\s*=\s*["']mp3Form["'][^>]*>(.*?)</form>"#).unwrap());
static FILENAME_A: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<input[^>]+name\s*=\s*["']filename["'][^>]+value\s*=\s*["']([^"']+)["']"#).unwrap());
static FILENAME_B: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<input[^>]+value\s*=\s*["']([^"']+)["'][^>]+name\s*=\s*["']filename["']"#).unwrap());
static HTML_TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
static OG_TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<meta[^>]+property\s*=\s*["']og:title["'][^>]+content\s*=\s*["']([^"']+)["']"#).unwrap());
static OG_IMAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<meta[^>]+property\s*=\s*["']og:image["'][^>]+content\s*=\s*["']([^"']+)["']"#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "infoq.com" | "www.infoq.com")
}

fn presentation_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if segs.len() < 2 {
        return None;
    }
    Some((*segs.last()?).to_string())
}

fn sign_url(base: &str, policy: &str, sig: &str, key_id: &str) -> Result<String, String> {
    let mut u = url::Url::parse(base).map_err(|e| format!("invalid InfoQ media URL: {e}"))?;
    u.query_pairs_mut()
        .append_pair("Policy", policy)
        .append_pair("Signature", sig)
        .append_pair("Key-Pair-Id", key_id);
    Ok(u.into())
}

#[derive(Debug, PartialEq)]
struct ParsedPage {
    title: Option<String>,
    thumbnail: Option<String>,
    video_url: Option<String>,
    audio_url: Option<String>,
}

fn parse_page(html: &str) -> Result<ParsedPage, String> {
    let policy = CF_POLICY.captures(html).map(|c| c[1].to_string());
    let sig = CF_SIG.captures(html).map(|c| c[1].to_string());
    let key_id = CF_KEY_ID.captures(html).map(|c| c[1].to_string());

    let sign = |raw: &str| -> Result<String, String> {
        match (&policy, &sig, &key_id) {
            (Some(p), Some(s), Some(k)) => sign_url(raw, p, s, k),
            _ => Err("InfoQ page is missing CloudFront signing parameters".into()),
        }
    };

    let video_url = match VIDEO_SRC.captures(html) {
        Some(c) => Some(sign(&c[1])?),
        None => None,
    };

    let audio_rel = MP3_FORM
        .captures(html)
        .and_then(|c| {
            let form = &c[1];
            FILENAME_A.captures(form).or_else(|| FILENAME_B.captures(form)).map(|m| m[1].to_string())
        })
        .filter(|s| !s.is_empty());
    let audio_url = match audio_rel {
        Some(rel) => {
            let joined = format!("https://ress.infoq.com/downloads/mp3downloads/{}", rel.trim_start_matches('/'));
            Some(sign(&joined)?)
        }
        None => None,
    };

    let title = OG_TITLE
        .captures(html)
        .map(|c| clean_html(&c[1]))
        .or_else(|| HTML_TITLE.captures(html).map(|c| clean_html(&c[1])))
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    let thumbnail = OG_IMAGE
        .captures(html)
        .map(|c| unescape_html(&c[1]))
        .filter(|u| u.starts_with("http"));

    Ok(ParsedPage {
        title,
        thumbnail,
        video_url,
        audio_url,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = presentation_id(url).ok_or("Unsupported InfoQ link: expected infoq.com/.../<slug>")?;
    let page = http.get(url, &[])?;
    if page.status >= 400 {
        return Err(format!("InfoQ answered HTTP {} for this page", page.status));
    }
    let parsed = parse_page(&page.body)?;
    let headers = vec![("Referer".to_string(), REFERER.to_string())];
    let mut formats: Vec<Format> = Vec::new();

    if let Some(video_url) = parsed.video_url.as_deref().filter(|u| u.starts_with("http")) {
        let ext = determine_ext(video_url, "mp4");
        let mut f = file_format("http-video", video_url, &ext);
        f.headers = headers.clone();
        formats.push(f);
    }

    // InfoQ sometimes renders mp3Form even when the MP3 file does not exist on the CDN.
    if let Some(audio_url) = parsed.audio_url.as_deref().filter(|u| u.starts_with("http"))
        && let Ok(s) = http.open(audio_url, &headers, Some((0, Some(0))))
        && s.status < 400
    {
        let ext = determine_ext(audio_url, "mp3");
        let mut f = file_format("http-audio", audio_url, &ext);
        f.vcodec = None;
        f.acodec = Some(ext);
        f.filesize = s.total.or(s.content_length);
        f.headers = headers;
        formats.push(f);
    }

    if formats.is_empty() {
        return Err(format!("InfoQ page {id} has no downloadable video or audio"));
    }

    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: parsed.title.unwrap_or(id),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: page.final_url,
        thumbnail: parsed.thumbnail,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert_eq!(
            presentation_id("http://www.infoq.com/presentations/A-Few-of-My-Favorite-Python-Things").as_deref(),
            Some("A-Few-of-My-Favorite-Python-Things")
        );
        assert_eq!(
            presentation_id("https://www.infoq.com/fr/presentations/changez-avis-sur-javascript/").as_deref(),
            Some("changez-avis-sur-javascript")
        );
        assert_eq!(presentation_id("https://www.infoq.com/presentations"), None);
    }

    #[test]
    fn parses_signed_video_and_audio() {
        let html = r#"
            <html><head>
                <title>Simple Made Easy</title>
                <meta property="og:image" content="https://res.infoq.com/thumb.jpg">
            </head><body>
                <script>
                    P.s = 'https://videoh.infoq.com/presentations/11-sep-simplemadeeasy.mp4';
                    InfoQConstants.scp = 'POL';
                    InfoQConstants.scs = 'SIG';
                    InfoQConstants.sck = 'KEY';
                </script>
                <form id="mp3Form" action="/mp3download.action">
                    <input type="hidden" name="filename" value="presentations/infoq-11-sep-simplemadeeasy.mp3"/>
                </form>
            </body></html>
        "#;
        let p = parse_page(html).unwrap();
        assert_eq!(p.title.as_deref(), Some("Simple Made Easy"));
        assert_eq!(p.thumbnail.as_deref(), Some("https://res.infoq.com/thumb.jpg"));
        assert_eq!(
            p.video_url.as_deref(),
            Some("https://videoh.infoq.com/presentations/11-sep-simplemadeeasy.mp4?Policy=POL&Signature=SIG&Key-Pair-Id=KEY")
        );
        assert_eq!(
            p.audio_url.as_deref(),
            Some("https://ress.infoq.com/downloads/mp3downloads/presentations/infoq-11-sep-simplemadeeasy.mp3?Policy=POL&Signature=SIG&Key-Pair-Id=KEY")
        );
    }

    #[test]
    fn missing_cf_auth_errors() {
        let html = r#"<script>P.s = 'https://videoh.infoq.com/x.mp4';</script>"#;
        assert!(parse_page(html).is_err());
    }
}
