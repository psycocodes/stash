//! Vocaroo voice recordings (`vocaroo.com/<id>`, `voca.ro/<id>`, `vocaroo.com/embed/<id>`).
//! Vocaroo has no recording titles or public metadata API; the HTML page is a single-page app shell
//! and the MP3 is served directly from `media1.vocaroo.com/mp3/<id>` (for 10-character IDs or
//! 12-character IDs starting with `1`) or `media.vocaroo.com/mp3/<id>` (older IDs), requiring a
//! `Referer: https://vocaroo.com/` header on `media1.vocaroo.com`.
//!
//! Independent implementation; yt-dlp's `vocaroo.py` (Unlicense) was read for the URL pattern,
//! media subdomain rule, and Referer header. Verified live on 2026-12-15 with yt-dlp test
//! recordings `1de8yA3LNe77`, `19cgWmKO6AmC`, and `12WqtjLnpj6g`: `media1.vocaroo.com/mp3/<id>`
//! answered `206` (`audio/mpeg`; 158,405, 23,214, and 96,548 bytes) with `Referer: https://vocaroo.com/`
//! and `403` without it; `voca.ro/1de8yA3LNe77` redirected `301` to `vocaroo.com/1de8yA3LNe77`;
//! `vocaroo.com/embed/1de8yA3LNe77` answered `200`; expired test ID `12D52rgpzkB0` answered `404`.
//! Legacy non-`media1` IDs on `media.vocaroo.com` are UNVERIFIED against a live legacy recording.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};

pub const NAME: &str = "vocaroo";

const REFERER: &str = "https://vocaroo.com/";

pub fn matches(host: &str) -> bool {
    matches!(host, "vocaroo.com" | "www.vocaroo.com" | "voca.ro" | "www.voca.ro")
}

/// The alphanumeric recording id from `vocaroo.com/<id>`, `voca.ro/<id>`, or `vocaroo.com/embed/<id>`.
fn audio_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let id = match segs.as_slice() {
        ["embed", id] => *id,
        [id] if *id != "embed" => *id,
        _ => return None,
    };
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).then(|| id.to_string())
}

fn media_url(id: &str) -> String {
    let subdomain = if id.len() == 10 || (id.len() == 12 && id.starts_with('1')) { "media1" } else { "media" };
    format!("https://{subdomain}.vocaroo.com/mp3/{id}")
}

fn build_media(id: &str, filesize: Option<u64>) -> Media {
    let mut format = file_format("mp3", &media_url(id), "mp3");
    format.filesize = filesize;
    format.headers.push(("Referer".into(), REFERER.into()));
    Media {
        id: id.to_string(),
        title: format!("Vocaroo {id}"),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: format!("https://vocaroo.com/{id}"),
        thumbnail: None,
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = audio_id(url).ok_or("Unsupported Vocaroo link: expected vocaroo.com/<id>, voca.ro/<id>, or vocaroo.com/embed/<id>")?;
    let src = media_url(&id);
    let headers = vec![("Referer".into(), REFERER.into())];
    let probe = http.open(&src, &headers, Some((0, Some(0))))?;
    if probe.status == 404 {
        return Err("This Vocaroo recording was not found or has expired".into());
    }
    if probe.status == 403 {
        return Err("Vocaroo refused access to this recording (HTTP 403)".into());
    }
    if probe.status >= 400 {
        return Err(format!("Vocaroo answered HTTP {} for this recording", probe.status));
    }
    let filesize = probe.total.or(probe.content_length);
    Ok(Extracted::Media(build_media(&id, filesize)))
}

#[cfg(test)]
mod tests {
    use super::{audio_id, build_media, matches, media_url, NAME, REFERER};

    #[test]
    fn hosts() {
        assert!(matches("vocaroo.com"));
        assert!(matches("www.vocaroo.com"));
        assert!(matches("voca.ro"));
        assert!(matches("www.voca.ro"));
        assert!(!matches("media1.vocaroo.com"));
        assert!(!matches("vocaroo.com.example.org"));
    }

    #[test]
    fn links() {
        assert_eq!(audio_id("https://vocaroo.com/1de8yA3LNe77").as_deref(), Some("1de8yA3LNe77"));
        assert_eq!(audio_id("https://www.vocaroo.com/1de8yA3LNe77/").as_deref(), Some("1de8yA3LNe77"));
        assert_eq!(audio_id("https://voca.ro/12D52rgpzkB0").as_deref(), Some("12D52rgpzkB0"));
        assert_eq!(audio_id("https://www.voca.ro/12D52rgpzkB0").as_deref(), Some("12D52rgpzkB0"));
        assert_eq!(audio_id("https://vocaroo.com/embed/12WqtjLnpj6g?autoplay=0").as_deref(), Some("12WqtjLnpj6g"));
        assert_eq!(audio_id("http://vocaroo.com/19cgWmKO6AmC").as_deref(), Some("19cgWmKO6AmC"));
        assert_eq!(audio_id("https://vocaroo.com/"), None);
        assert_eq!(audio_id("https://vocaroo.com/embed"), None);
        assert_eq!(audio_id("https://vocaroo.com/embed/"), None);
        assert_eq!(audio_id("https://vocaroo.com/embed/12WqtjLnpj6g/extra"), None);
        assert_eq!(audio_id("https://vocaroo.com/bad-id"), None);
        assert_eq!(audio_id("https://example.com/1de8yA3LNe77"), None);
    }

    #[test]
    fn media_hosts() {
        assert_eq!(media_url("1de8yA3LNe77"), "https://media1.vocaroo.com/mp3/1de8yA3LNe77");
        assert_eq!(media_url("1234567890"), "https://media1.vocaroo.com/mp3/1234567890");
        assert_eq!(media_url("2de8yA3LNe77"), "https://media.vocaroo.com/mp3/2de8yA3LNe77");
        assert_eq!(media_url("abc123"), "https://media.vocaroo.com/mp3/abc123");
    }

    #[test]
    fn media_shape() {
        let m = build_media("1de8yA3LNe77", Some(158405));
        assert_eq!(m.id, "1de8yA3LNe77");
        assert_eq!(m.title, "Vocaroo 1de8yA3LNe77");
        assert_eq!(m.extractor, NAME);
        assert_eq!(m.webpage_url, "https://vocaroo.com/1de8yA3LNe77");
        assert_eq!(m.formats.len(), 1);
        let f = &m.formats[0];
        assert_eq!(f.url, "https://media1.vocaroo.com/mp3/1de8yA3LNe77");
        assert_eq!(f.ext, "mp3");
        assert_eq!(f.vcodec, None);
        assert_eq!(f.acodec.as_deref(), Some("mp3"));
        assert_eq!(f.filesize, Some(158405));
        assert_eq!(f.headers, vec![("Referer".to_string(), REFERER.to_string())]);
    }
}
