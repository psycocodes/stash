//! Dropbox shared files (`/s/<id>` and `/scl/fi/<id>/<name>?rlkey=…`): the original file, fetched
//! through the `dl=1` form of the share link. Shared folders (`/sh/`, `/scl/fo/`) are not supported.
//! Password-protected links are not handled; they fail with a plain error.
//!
//! Independent implementation; yt-dlp's `dropbox.py` (Unlicense) was read for the link shapes and
//! for the `dl=1` original-file fallback. Verified live on 2026-12-15 with yt-dlp's test link
//! `/s/nelirfsxnmcfbfh`: `dl=1` redirects to `/scl/fi/…`, then to the content host, which answers
//! the file (206 with `Content-Disposition` and the total size). Only a 1-byte range was read.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};

pub const NAME: &str = "dropbox";

pub fn matches(host: &str) -> bool {
    matches!(host, "dropbox.com" | "www.dropbox.com")
}

/// The share id and the link rewritten to `dl=1` (keeping `rlkey`, which `/scl/fi/` links need).
fn target(url: &str) -> Result<(String, url::Url), String> {
    let mut u = url::Url::parse(url).map_err(|_| "Unsupported Dropbox link".to_string())?;
    let id = share_id(u.path()).ok_or("Unsupported Dropbox link: shared files (/s/… or /scl/fi/…) work; shared folders do not")?.to_string();
    // `/e/scl/fi/…` is the embed form of `/scl/fi/…`; the file is served from the plain path.
    if let Some(plain) = u.path().strip_prefix("/e/").map(|p| format!("/{p}")) {
        u.set_path(&plain);
    }
    let keep: Vec<(String, String)> = u.query_pairs().filter(|(k, _)| k != "dl").map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    u.query_pairs_mut().clear().extend_pairs(keep).append_pair("dl", "1");
    Ok((id, u))
}

fn share_id(path: &str) -> Option<&str> {
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        ["s", id, ..] | ["scl", "fi", id, ..] | ["e", "scl", "fi", id, ..] => Some(id),
        _ => None,
    }
}

/// File name from `Content-Disposition`; `filename*` (UTF-8, percent-encoded) wins over `filename`.
fn disposition_name(d: &str) -> Option<String> {
    if let Some(v) = d.split("filename*=UTF-8''").nth(1) {
        let raw = v.split(';').next().unwrap_or(v);
        return Some(url::form_urlencoded::parse(format!("x={}", raw.replace('+', "%2B")).as_bytes()).next()?.1.into_owned());
    }
    Some(d.split("filename=\"").nth(1)?.split('"').next()?.to_string())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, dl) = target(url)?;
    // A 1-byte range: the response headers carry the file name and total size without a download.
    let s = http.open(dl.as_str(), &[], Some((0, Some(0))))?;
    if s.status >= 400 || s.content_type.starts_with("text/html") {
        return Err("This Dropbox link did not serve a file: it may be removed, not shared publicly, or password-protected".into());
    }
    let name = s.content_disposition.as_deref().and_then(disposition_name).unwrap_or_else(|| id.clone());
    let ext = ytdlp_utils::determine_ext(&name, "mp4");
    let title = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem).to_string();
    let mut format = file_format("original", dl.as_str(), &ext);
    format.filesize = s.total.or(s.content_length);
    Ok(Extracted::Media(Media {
        id,
        title,
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: None,
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{disposition_name, share_id, target};

    #[test]
    fn links() {
        let (id, u) = target("https://www.dropbox.com/s/nelirfsxnmcfbfh?dl=0").unwrap();
        assert_eq!((id.as_str(), u.as_str()), ("nelirfsxnmcfbfh", "https://www.dropbox.com/s/nelirfsxnmcfbfh?dl=1"));
        let (_, u) = target("https://www.dropbox.com/scl/fi/cttk/x.mp4?rlkey=abc&dl=0").unwrap();
        assert_eq!(u.as_str(), "https://www.dropbox.com/scl/fi/cttk/x.mp4?rlkey=abc&dl=1");
        assert!(target("https://www.dropbox.com/sh/2mgpiuq7kv8nqdf/AABy?dl=0").is_err());
        assert!(target("https://www.dropbox.com/scl/fo/zjfq/A/B.mp4?dl=0").is_err());
        let (id, u) = target("https://www.dropbox.com/e/scl/fi/r2kd/DJI_0003.MP4?dl=0&rlkey=w").unwrap();
        assert_eq!((id.as_str(), u.as_str()), ("r2kd", "https://www.dropbox.com/scl/fi/r2kd/DJI_0003.MP4?rlkey=w&dl=1"));
        assert_eq!(share_id("/scl/fi/cttk/x.mp4"), Some("cttk"));
    }

    #[test]
    fn names() {
        let d = "attachment; filename=\"youtube-dl test video '?BaW.mp4\"; filename*=UTF-8''youtube-dl%20test%20video%20%27%C3%A4BaW.mp4";
        assert_eq!(disposition_name(d).as_deref(), Some("youtube-dl test video 'äBaW.mp4"));
        assert_eq!(disposition_name("attachment; filename=\"a+b.mp4\"").as_deref(), Some("a+b.mp4"));
    }
}
