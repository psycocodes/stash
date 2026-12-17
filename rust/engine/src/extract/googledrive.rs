//! Google Drive shared files (`drive.google.com/file/d/<id>/view`, `open?id=`, `uc?id=`): the original
//! file from drive.usercontent.google.com. A file Google scans first answers with a warning page; its
//! download form is followed once. Folders, Google Docs/Sheets and files not shared "anyone with the
//! link" fail with an error. Duration, thumbnails and subtitles are not listed (they need the Drive
//! playback API).
//!
//! Independent implementation; yt-dlp's `googledrive.py` (Unlicense) was read for the download URL,
//! the `confirm=t` parameter and the warning-form action. Verified live on 2026-12-15 with yt-dlp's
//! test file `0ByeS4oOUV-49Zzh4R1J6R09zazQ`: 200, `attachment; filename="Big Buck Bunny.mp4"`, 185972864 bytes.
//! The warning-form branch is NOT verified live (no large file was tested).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use std::io::Read;
use std::sync::LazyLock;

pub const NAME: &str = "googledrive";

static HIDDEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<input type="hidden" name="([^"]+)" value="([^"]*)""#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "drive.google.com" | "drive.usercontent.google.com")
}

/// The file id from `/file/d/<id>/…` or an `id=` query parameter (`open`, `uc`, `download`).
fn file_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.collect();
    let id = match segs.as_slice() {
        ["file", "d", id, ..] => id.to_string(),
        _ => u.query_pairs().find(|(k, _)| k == "id")?.1.into_owned(),
    };
    // The id goes into a URL, so only the characters Drive uses are accepted.
    (id.len() >= 28 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')).then_some(id)
}

/// `filename="…"` from Content-Disposition.
fn disposition_name(d: &str) -> Option<String> {
    Some(d.split("filename=\"").nth(1)?.split('"').next()?.to_string())
}

/// The warning form's action with its hidden fields as query parameters.
fn confirm_url(page: &str) -> Option<String> {
    let action = page.split("id=\"download-form\"").nth(1)?.split("action=\"").nth(1)?.split('"').next()?;
    let mut u = url::Url::parse(&action.replace("&amp;", "&")).ok()?;
    let fields: Vec<(String, String)> = HIDDEN.captures_iter(page).map(|c| (c[1].to_string(), c[2].to_string())).collect();
    u.query_pairs_mut().extend_pairs(fields);
    Some(u.into())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = file_id(url).ok_or("Unsupported Google Drive link: expected a file link (drive.google.com/file/d/<id>)")?;
    let mut src = format!("https://drive.usercontent.google.com/download?id={id}&export=download&confirm=t");
    let mut s = http.open(&src, &[], Some((0, Some(0))))?;
    if s.content_disposition.is_none() && s.content_type.starts_with("text/html") {
        let mut page = Vec::new();
        s.reader.by_ref().take(1 << 20).read_to_end(&mut page).map_err(|e| e.to_string())?;
        let next = confirm_url(&String::from_utf8_lossy(&page)).ok_or("Google Drive did not serve the file: it may not be shared with anyone who has the link")?;
        s = http.open(&next, &[], Some((0, Some(0))))?;
        src = next;
    }
    let cd = s.content_disposition.as_deref().ok_or("Google Drive did not serve the file: it may not be shared with anyone who has the link")?;
    let name = disposition_name(cd).unwrap_or_else(|| id.clone());
    let ext = ytdlp_utils::determine_ext(&name, "mp4");
    let mut format = file_format("source", &src, &ext);
    format.filesize = s.total.or(s.content_length);
    Ok(Extracted::Media(Media {
        id,
        title: name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem).to_string(),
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
    use super::{disposition_name, file_id};

    #[test]
    fn ids() {
        let id = "0ByeS4oOUV-49Zzh4R1J6R09zazQ";
        assert_eq!(file_id(&format!("https://drive.google.com/file/d/{id}/view?usp=sharing")), Some(id.to_string()));
        assert_eq!(file_id(&format!("https://drive.google.com/open?id={id}")), Some(id.to_string()));
        assert_eq!(file_id(&format!("https://drive.usercontent.google.com/download?id={id}&export=download")), Some(id.to_string()));
        assert_eq!(file_id("https://drive.google.com/file/d/short/view"), None);
        assert_eq!(file_id(&format!("https://drive.google.com/file/d/{id}%22x/view")), None);
    }

    #[test]
    fn names() {
        assert_eq!(disposition_name("attachment; filename=\"Big Buck Bunny.mp4\"").as_deref(), Some("Big Buck Bunny.mp4"));
        assert_eq!(disposition_name("attachment"), None);
    }
}
