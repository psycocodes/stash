//! MediaFire public file links (`mediafire.com/file/<key>/<name>/file`, `/file/<key>`, `/?<key>`)
//! and public folders (`mediafire.com/folder/<key>/<name>`).
//!
//! Files use the public `api/1.5/file/get_info.php` endpoint for filename, size and MIME type, then
//! read the direct CDN URL (`https://download<NN>.mediafire.com/...`) from `id="downloadButton"` on
//! the file page (supporting both plain `href` and base64-encoded `data-scrambled-url`). Folders
//! expand into a playlist via `api/1.5/folder/get_content.php?content_type=files`. Password-protected,
//! private, malware-blocked and taken-down files fail with a clear error without bypasses.
//!
//! Independent implementation (yt-dlp has no MediaFire extractor). Verified live on 2026-12-15:
//! - File `j2tq12gr15jhq2r`: `file/get_info.php` returned `filename`, `size` (`233373`), `mimetype`,
//!   `password_protected: "no"`, `links.normal_download`; the page's `id="downloadButton"` had
//!   `href="https://download854.mediafire.com/..."`; `curl -I -r 0-63` on that CDN URL returned
//!   `HTTP/1.1 206 Partial Content` (`content-range: bytes 0-63/233373`).
//! - Folder `h2tkt00f7s2sh`: `folder/get_content.php?content_type=files` and `folder/get_info.php`
//!   returned the folder name and file entry, and the constructed `/file/<quickkey>/<filename>/file`
//!   link returned `HTTP/2 200`.
//! - Short link `/?j2tq12gr15jhq2r` redirected (`301`) to `/file/j2tq12gr15jhq2r/...`.
//! - Flagged file `7f8x0azhs3pb1wm` (`flag: "256"`) served `MalwareAdvisory`/`deferredDownloadButton`
//!   with no `downloadButton`; missing key `123456789012345` returned API error `110`.
//! - `data-scrambled-url` base64 decoding was not observed live on the tested file and is verified
//!   in unit tests only.

use super::encode_path;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "mediafire";

const API: &str = "https://www.mediafire.com/api/1.5";
const MAX_FOLDER_CHUNKS: usize = 100;

static DOWNLOAD_BUTTON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<[a-zA-Z]+\b[^>]*\bid\s*=\s*["']downloadButton["'][^>]*>"#).unwrap());
static SCRAMBLED_ATTR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\bdata-scrambled-url\s*=\s*["']([^"']+)["']"#).unwrap());
static HREF_ATTR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\bhref\s*=\s*["']([^"']+)["']"#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "mediafire.com" | "www.mediafire.com" | "m.mediafire.com")
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Target {
    File(String),
    Folder(String, Option<String>),
    Short(String),
}

fn valid_key(s: &str) -> bool {
    s.len() >= 5 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    let segs: Vec<&str> = u.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect()).unwrap_or_default();
    match segs.as_slice() {
        ["file" | "file_premium" | "download" | "view" | "listen" | "watch", key, ..] if valid_key(key) => {
            Some(Target::File((*key).to_string()))
        }
        ["folder", key] if valid_key(key) => Some(Target::Folder((*key).to_string(), None)),
        ["folder", key, name, ..] if valid_key(key) => {
            let decoded = url::form_urlencoded::parse(format!("x={}", name.replace('+', "%2B")).as_bytes())
                .next()
                .map(|(_, v)| v.into_owned())
                .filter(|s| !s.is_empty());
            Some(Target::Folder((*key).to_string(), decoded))
        }
        [] | ["download.php"] => {
            let first = u.query()?.split('&').next()?.trim_end_matches('/');
            if !first.contains('=') && valid_key(first) {
                Some(Target::Short(first.to_string()))
            } else {
                None
            }
        }
        _ => None,
    }
}

enum ApiErr {
    NotFound(String),
    Other(String),
}

impl From<ApiErr> for String {
    fn from(e: ApiErr) -> Self {
        match e {
            ApiErr::NotFound(s) | ApiErr::Other(s) => s,
        }
    }
}

fn api_url(path: &str, params: &[(&str, &str)]) -> Result<String, ApiErr> {
    let mut u = url::Url::parse(&format!("{API}/{path}")).map_err(|e| ApiErr::Other(e.to_string()))?;
    {
        let mut q = u.query_pairs_mut();
        for (k, v) in params {
            q.append_pair(k, v);
        }
        q.append_pair("response_format", "json");
    }
    Ok(u.into())
}

fn api_get(http: &Http, path: &str, params: &[(&str, &str)]) -> Result<Value, ApiErr> {
    let url = api_url(path, params)?;
    let page = http.get(&url, &[("Accept", "application/json")]).map_err(ApiErr::Other)?;
    let v: Value = serde_json::from_str(&page.body)
        .map_err(|e| ApiErr::Other(format!("MediaFire returned HTTP {} (invalid JSON: {e})", page.status)))?;
    let resp = &v["response"];
    if resp["result"].as_str() == Some("Success") {
        return Ok(resp.clone());
    }
    let code = resp["error"].as_i64().unwrap_or(0);
    let msg = resp["message"].as_str().unwrap_or("").trim();
    match code {
        105 | 110 | 112 => Err(ApiErr::NotFound("This MediaFire link is unavailable (invalid, removed, or taken down)".into())),
        114 => Err(ApiErr::Other("This MediaFire item is private and cannot be accessed".into())),
        293 => Err(ApiErr::Other("This MediaFire file was taken down and is no longer available".into())),
        _ if page.status == 404 => Err(ApiErr::NotFound("This MediaFire link was not found".into())),
        _ if !msg.is_empty() => Err(ApiErr::Other(format!("MediaFire error ({code}): {msg}"))),
        _ => Err(ApiErr::Other(format!("MediaFire returned HTTP {}", page.status))),
    }
}

/// Decode standard or URL-safe base64 (with or without `=` padding).
pub(super) fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0u32);
    for b in s.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=') {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    (bits != 6).then_some(out)
}

fn decode_scrambled_url(raw: &str) -> Option<String> {
    let unescaped = ytdlp_utils::unescape_html(raw.trim());
    let bytes = base64_decode(&unescaped)?;
    let decoded = String::from_utf8(bytes).ok()?;
    let url = ytdlp_utils::unescape_html(decoded.trim());
    (url.starts_with("http://") || url.starts_with("https://")).then_some(url)
}

fn extract_download_url(html: &str) -> Option<String> {
    let tag = DOWNLOAD_BUTTON.find(html)?.as_str();
    if let Some(c) = SCRAMBLED_ATTR.captures(tag) {
        if let Some(u) = decode_scrambled_url(&c[1]) {
            return Some(u);
        }
    }
    if let Some(c) = HREF_ATTR.captures(tag) {
        let href = ytdlp_utils::unescape_html(c[1].trim());
        if href.starts_with("http://") || href.starts_with("https://") {
            return Some(href);
        }
    }
    None
}

fn diagnose_html(html: &str, status: u16) -> String {
    let lower = html.to_ascii_lowercase();
    if lower.contains("name=\"downloadp\"") || lower.contains("password protected") || lower.contains("enter password") {
        "This MediaFire file is password-protected; password-protected files are not supported".into()
    } else if lower.contains("deferreddownloadbutton") || lower.contains("malwareadvisory") || lower.contains("dangerous file blocked") {
        "This MediaFire file is blocked by MediaFire's security filter".into()
    } else if lower.contains("invalid or deleted file") || lower.contains("something appears to be missing") || lower.contains("errorfilemissing") {
        "This MediaFire file is unavailable (removed, taken down, or invalid link)".into()
    } else if status >= 400 {
        format!("MediaFire answered HTTP {status} for this file")
    } else {
        "MediaFire gave no download link for this file".into()
    }
}

fn is_ext(ext: &str) -> bool {
    !ext.is_empty() && ext.len() <= 10 && ext.chars().all(|c| c.is_ascii_alphanumeric())
}

fn ext_from_name(name: &str) -> Option<String> {
    let (_, ext) = name.rsplit_once('.')?;
    is_ext(ext).then(|| ext.to_ascii_lowercase())
}

fn file_stem(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && is_ext(ext) => stem,
        _ => name,
    }
}

fn ext_from_mime(ct: &str) -> Option<&'static str> {
    let ct = ct.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    Some(match ct.as_str() {
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "video/x-matroska" => "mkv",
        "video/quicktime" => "mov",
        "video/mp2t" => "ts",
        "audio/mpeg" => "mp3",
        "audio/mp4" | "audio/x-m4a" => "m4a",
        "audio/ogg" | "audio/opus" => "ogg",
        "audio/webm" => "weba",
        "audio/flac" | "audio/x-flac" => "flac",
        "audio/wav" | "audio/x-wav" => "wav",
        "application/pdf" => "pdf",
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "text/plain" => "txt",
        "text/markdown" => "md",
        "application/zip" => "zip",
        "application/json" => "json",
        _ => return None,
    })
}

/// Codec markers matching `generic.rs` for direct files: media extensions/MIME types get
/// `"unknown"` markers; non-media files (archives, documents, images) keep `(None, None)`.
fn media_kind(ext: &str, mimetype: &str) -> (Option<String>, Option<String>) {
    match ext {
        "mp4" | "webm" | "mkv" | "mov" | "ts" | "m4v" | "3gp" | "m3u8" => (Some("unknown".into()), Some("unknown".into())),
        "mp3" | "m4a" | "ogg" | "opus" | "weba" | "flac" | "wav" | "aac" => (None, Some("unknown".into())),
        _ => {
            let mt = mimetype.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
            if mt.starts_with("video/") {
                (Some("unknown".into()), Some("unknown".into()))
            } else if mt.starts_with("audio/") {
                (None, Some("unknown".into()))
            } else {
                (None, None)
            }
        }
    }
}

fn extract_file(http: &Http, key: &str, url: &str) -> Result<Extracted, ApiErr> {
    let resp = api_get(http, "file/get_info.php", &[("quick_key", key)])?;
    let fi = &resp["file_info"];
    if fi.is_null() {
        return Err(ApiErr::NotFound("This MediaFire file was not found".into()));
    }
    if fi["password_protected"].as_str() == Some("yes") || fi["password_protected"].as_bool() == Some(true) {
        return Err(ApiErr::Other("This MediaFire file is password-protected; password-protected files are not supported".into()));
    }
    if fi["privacy"].as_str() == Some("private") {
        return Err(ApiErr::Other("This MediaFire file is private and cannot be downloaded".into()));
    }
    let filename = fi["filename"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiErr::Other("MediaFire gave no filename for this file".to_string()))?
        .to_string();
    let filesize = fi["size"].as_u64().or_else(|| fi["size"].as_str().and_then(|s| s.parse().ok()));
    let mimetype = fi["mimetype"].as_str().unwrap_or("");
    let uploader = fi["owner_name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);

    let page_url = fi["links"]["normal_download"]
        .as_str()
        .filter(|s| s.starts_with("http://") || s.starts_with("https://"))
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://www.mediafire.com/file/{key}"));

    let page = http.get(&page_url, &[]).map_err(ApiErr::Other)?;
    let dl_url = extract_download_url(&page.body).ok_or_else(|| ApiErr::Other(diagnose_html(&page.body, page.status)))?;

    let ext = ext_from_name(&filename)
        .or_else(|| ext_from_mime(mimetype).map(str::to_string))
        .unwrap_or_else(|| "bin".into());
    let (vcodec, acodec) = media_kind(&ext, mimetype);
    let format = Format {
        id: "direct".into(),
        url: dl_url,
        protocol: Protocol::Https,
        ext,
        vcodec,
        acodec,
        height: None,
        fps: None,
        bitrate: None,
        filesize,
        language: None,
        preferred: true,
        animated_gif: false,
        headers: vec![],
    };
    Ok(Extracted::Media(Media {
        id: key.to_string(),
        title: filename.clone(),
        uploader,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: None,
        formats: vec![format],
        subtitles: vec![],
        filename: Some(filename), live: false,
    }))
}

fn extract_folder(http: &Http, key: &str, slug: Option<&str>) -> Result<Extracted, ApiErr> {
    let mut entries = Vec::new();
    for chunk in 1..=MAX_FOLDER_CHUNKS {
        let chunk_s = chunk.to_string();
        let resp = api_get(
            http,
            "folder/get_content.php",
            &[("folder_key", key), ("content_type", "files"), ("chunk", &chunk_s), ("chunk_size", "1000")],
        )?;
        let fc = &resp["folder_content"];
        if let Some(files) = fc["files"].as_array() {
            for f in files {
                let Some(qk) = f["quickkey"].as_str().filter(|s| !s.is_empty()) else {
                    continue;
                };
                let name = f["filename"].as_str().map(str::trim).filter(|s| !s.is_empty());
                let url = match name {
                    Some(n) => format!("https://www.mediafire.com/file/{}/{}/file", encode_path(qk), encode_path(n).replace('/', "%2F")),
                    None => format!("https://www.mediafire.com/file/{qk}"),
                };
                let title = name.map(|n| file_stem(n).to_string());
                entries.push(PlaylistEntry { kind: None, url, title, thumbnail: None, duration: None });
            }
        }
        if fc["more_chunks"].as_str() != Some("yes") {
            break;
        }
    }
    if entries.is_empty() {
        return Err(ApiErr::Other("This MediaFire folder has no public files".into()));
    }
    let title = api_get(http, "folder/get_info.php", &[("folder_key", key)])
        .ok()
        .and_then(|r| r["folder_info"]["name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
        .or_else(|| slug.map(|s| s.replace('_', " ")))
        .unwrap_or_else(|| format!("MediaFire folder {key}"));

    Ok(Extracted::Playlist(Playlist {
        id: key.to_string(),
        title,
        extractor: NAME.into(),
        entries,
        thumbnail: None,
    }))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let target = parse_target(url)
        .ok_or("Unsupported MediaFire link: expected a file or folder link (mediafire.com/file/<key> or mediafire.com/folder/<key>)")?;
    match target {
        Target::File(key) => extract_file(http, &key, url).map_err(Into::into),
        Target::Folder(key, slug) => extract_folder(http, &key, slug.as_deref()).map_err(Into::into),
        Target::Short(key) => match extract_file(http, &key, url) {
            Ok(ex) => Ok(ex),
            Err(ApiErr::NotFound(file_err)) => match extract_folder(http, &key, None) {
                Ok(ex) => Ok(ex),
                Err(ApiErr::NotFound(_)) => Err(file_err),
                Err(e) => Err(e.into()),
            },
            Err(e) => Err(e.into()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_matching() {
        assert!(matches("mediafire.com"));
        assert!(matches("www.mediafire.com"));
        assert!(matches("m.mediafire.com"));
        assert!(!matches("download854.mediafire.com"));
        assert!(!matches("example.com"));
    }

    #[test]
    fn url_parsing() {
        assert_eq!(
            parse_target("https://www.mediafire.com/file/j2tq12gr15jhq2r/MediaFire_Press_Release_-_Free_iPad_App.docx/file"),
            Some(Target::File("j2tq12gr15jhq2r".into()))
        );
        assert_eq!(parse_target("https://www.mediafire.com/file/j2tq12gr15jhq2r"), Some(Target::File("j2tq12gr15jhq2r".into())));
        assert_eq!(parse_target("https://www.mediafire.com/?j2tq12gr15jhq2r"), Some(Target::Short("j2tq12gr15jhq2r".into())));
        assert_eq!(
            parse_target("https://www.mediafire.com/?j2tq12gr15jhq2r&dkey=abc"),
            Some(Target::Short("j2tq12gr15jhq2r".into()))
        );
        assert_eq!(
            parse_target("https://www.mediafire.com/folder/h2tkt00f7s2sh/MediaFire_iOS_Update"),
            Some(Target::Folder("h2tkt00f7s2sh".into(), Some("MediaFire_iOS_Update".into())))
        );
        assert_eq!(parse_target("https://www.mediafire.com/folder/h2tkt00f7s2sh"), Some(Target::Folder("h2tkt00f7s2sh".into(), None)));
        assert_eq!(parse_target("https://www.mediafire.com/"), None);
        assert_eq!(parse_target("https://www.mediafire.com/login"), None);
        assert_eq!(parse_target("https://www.mediafire.com/error.php?errno=320"), None);
    }

    #[test]
    fn download_button_extraction() {
        let normal = r#"<a class="input popsok" aria-label="Download file" href="https://download854.mediafire.com/abc/j2tq12gr15jhq2r/Sample+File.docx" id="downloadButton" rel="nofollow">Download</a>"#;
        assert_eq!(
            extract_download_url(normal).as_deref(),
            Some("https://download854.mediafire.com/abc/j2tq12gr15jhq2r/Sample+File.docx")
        );

        let scrambled = r#"<a id='downloadButton' href='#' data-scrambled-url='aHR0cHM6Ly9kb3dubG9hZDEyMy5tZWRpYWZpcmUuY29tL2FiYy90ZXN0LnppcA'>Download</a>"#;
        assert_eq!(extract_download_url(scrambled).as_deref(), Some("https://download123.mediafire.com/abc/test.zip"));

        let placeholder = r#"<a id="downloadButton" href="javascript:void(0)">Wait</a>"#;
        assert_eq!(extract_download_url(placeholder), None);
        assert_eq!(extract_download_url("<html><body>no button</body></html>"), None);
    }

    #[test]
    fn names_and_codecs() {
        assert_eq!(ext_from_name("My Video.MP4").as_deref(), Some("mp4"));
        assert_eq!(ext_from_name("README"), None);
        assert_eq!(file_stem("Photo.JPG"), "Photo");
        assert_eq!(file_stem(".gitignore"), ".gitignore");

        assert_eq!(media_kind("mp4", "application/octet-stream"), (Some("unknown".into()), Some("unknown".into())));
        assert_eq!(media_kind("mp3", "audio/mpeg"), (None, Some("unknown".into())));
        assert_eq!(media_kind("avi", "video/x-msvideo"), (Some("unknown".into()), Some("unknown".into())));
        assert_eq!(media_kind("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"), (None, None));
        assert_eq!(media_kind("zip", "application/zip"), (None, None));
    }

    #[test]
    fn html_error_diagnostics() {
        assert!(diagnose_html(r#"<form name="downloadp">Enter Password</form>"#, 200).contains("password-protected"));
        assert!(diagnose_html(r#"<div class="errorFileMissing">Invalid or Deleted File.</div>"#, 200).contains("unavailable"));
        assert!(diagnose_html(r#"<button id="deferredDownloadButton" class="MalwareAdvisory">"#, 200).contains("security filter"));
    }
}
