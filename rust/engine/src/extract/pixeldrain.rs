//! Pixeldrain shared files (`/u/<id>`, `/api/file/<id>`) and lists (`/l/<id>`, `/api/list/<id>`)
//! through the public JSON API (`GET /api/file/<id>/info`, `GET /api/list/<id>`), downloading via
//! `GET /api/file/<id>?download`. Files keep their real server-reported name in `Media::filename`
//! and are typed as video, audio, or plain non-media files from `mime_type` (falling back to the
//! file extension). Captcha-gated and rate-limited items fail with a clear error; no captcha bypass
//! is attempted.
//!
//! Independent implementation built from Pixeldrain's public API documentation
//! (`https://pixeldrain.net/api`). Verified live on 2026-12-15 against `pixeldrain.net`
//! (`pixeldrain.com` timed out from this network): `GET /api/file/VFjemoqC/info` answered `200`
//! (`youtube-dl_test_video.mp4`, `1828366` bytes, `video/mp4`, `can_download: true`),
//! `GET /api/file/VFjemoqC?download` with `Range: bytes=0-100` answered `206 Partial Content`,
//! `GET /api/file/VFjemoqC/thumbnail` answered `200` (`image/png`), and missing file/list IDs
//! answered `404` with `{"success":false,"value":"not_found",...}`. Populated `/api/list/<id>`
//! responses follow the API documentation (UNVERIFIED against a live non-empty list).

use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol};
use serde_json::Value;

pub const NAME: &str = "pixeldrain";

pub fn matches(host: &str) -> bool {
    matches!(host.trim_start_matches("www."), "pixeldrain.com" | "pixeldrain.net")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    File,
    List,
}

fn valid_id(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `(canonical_host, kind, id)` from `/u/<id>`, `/l/<id>`, `/api/file/<id>[/info]`, `/api/list/<id>`.
fn link_ref(url: &str) -> Option<(&'static str, Kind, String)> {
    let u = url::Url::parse(url).ok()?;
    let raw_host = u.host_str()?.to_ascii_lowercase();
    let host = match raw_host.trim_start_matches("www.") {
        "pixeldrain.com" => "pixeldrain.com",
        "pixeldrain.net" => "pixeldrain.net",
        _ => return None,
    };
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let (kind, id) = match segs.as_slice() {
        ["u", id] | ["api", "file", id] | ["api", "file", id, "info"] => (Kind::File, *id),
        ["l", id] | ["api", "list", id] => (Kind::List, *id),
        _ => return None,
    };
    valid_id(id).then(|| (host, kind, id.to_string()))
}

fn ext_from_name(name: &str) -> Option<String> {
    let (_, ext) = name.rsplit_once('.')?;
    (!ext.is_empty() && ext.len() <= 10 && ext.chars().all(|c| c.is_ascii_alphanumeric())).then(|| ext.to_ascii_lowercase())
}

fn ext_from_mime(ct: &str) -> Option<&'static str> {
    let ct = ct.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    Some(match ct.as_str() {
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "video/x-matroska" => "mkv",
        "video/quicktime" => "mov",
        "video/mp2t" => "ts",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/mp4" | "audio/x-m4a" => "m4a",
        "audio/ogg" | "audio/opus" => "ogg",
        "audio/webm" => "weba",
        "audio/flac" | "audio/x-flac" => "flac",
        "audio/wav" | "audio/x-wav" => "wav",
        "audio/aac" => "aac",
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

/// Codecs follow `generic.rs`'s convention for direct files: `video/*` gets `Some("unknown")` for
/// both codecs, `audio/*` gets audio `Some("unknown")`, and non-media files get `(None, None)`.
/// Empty or `application/octet-stream` MIME types fall back to the file extension.
fn media_kind(mime_type: &str, ext: &str) -> (Option<String>, Option<String>) {
    let mt = mime_type.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    if mt.starts_with("video/") {
        return (Some("unknown".into()), Some("unknown".into()));
    }
    if mt.starts_with("audio/") {
        return (None, Some("unknown".into()));
    }
    if mt.is_empty() || mt == "application/octet-stream" {
        return match ext {
            "mp4" | "webm" | "mkv" | "mov" | "ts" | "m4v" | "3gp" | "m3u8" => (Some("unknown".into()), Some("unknown".into())),
            "mp3" | "m4a" | "ogg" | "opus" | "weba" | "flac" | "wav" | "aac" => (None, Some("unknown".into())),
            _ => (None, None),
        };
    }
    (None, None)
}

fn restriction_error(code: &str, msg: Option<&str>, kind: &str) -> String {
    let detail = msg.map(str::trim).filter(|s| !s.is_empty());
    match code {
        "not_found" => format!("This Pixeldrain {kind} was not found"),
        "ip_rate_limit_reached" => "Pixeldrain rate-limited this IP address; try again later".into(),
        "file_rate_limited_captcha_required"
        | "virus_detected_captcha_required"
        | "ip_download_limited_captcha_required"
        | "server_overload_captcha_required" => match detail {
            Some(m) => format!("Pixeldrain requires a captcha to download this file ({m})"),
            None => "Pixeldrain requires a captcha to download this file".into(),
        },
        "max_concurrent_downloads" => "Pixeldrain refused the download: too many concurrent downloads from this IP".into(),
        "transfer_limit_exceeded" | "download_limit_exceeded" => "Pixeldrain free transfer limit exceeded for this file or IP".into(),
        "hotlink_detected" => "Pixeldrain refused hotlinking for this file".into(),
        "unavailable_for_legal_reasons" => "This Pixeldrain file is unavailable for legal reasons".into(),
        c if c.contains("captcha") => match detail {
            Some(m) => format!("Pixeldrain requires a captcha to download this file ({m})"),
            None => "Pixeldrain requires a captcha to download this file".into(),
        },
        c if c.contains("rate_limit") || c.contains("limit_exceeded") => match detail {
            Some(m) => format!("Pixeldrain rate-limited this request ({m})"),
            None => "Pixeldrain rate-limited this request".into(),
        },
        _ => match detail {
            Some(m) => format!("Pixeldrain error ({code}): {m}"),
            None => format!("Pixeldrain error: {code}"),
        },
    }
}

fn get_api_json(http: &Http, url: &str, kind: &str) -> Result<Value, String> {
    let page = http.get(url, &[])?;
    let parsed = serde_json::from_str::<Value>(&page.body);
    if let Ok(ref v) = parsed {
        if v["success"].as_bool() == Some(false) || page.status >= 400 {
            let code = v["value"].as_str().unwrap_or("");
            let msg = v["message"].as_str();
            if !code.is_empty() {
                return Err(restriction_error(code, msg, kind));
            }
            if page.status == 429 {
                return Err(restriction_error("ip_rate_limit_reached", msg, kind));
            }
            if page.status == 404 {
                return Err(restriction_error("not_found", msg, kind));
            }
            if page.status == 451 {
                return Err(restriction_error("unavailable_for_legal_reasons", msg, kind));
            }
            return Err(match msg.map(str::trim).filter(|s| !s.is_empty()) {
                Some(m) => format!("Pixeldrain returned HTTP {}: {m}", page.status),
                None => format!("Pixeldrain returned HTTP {}", page.status),
            });
        }
    }
    if page.status == 429 {
        return Err(restriction_error("ip_rate_limit_reached", None, kind));
    }
    if page.status == 404 {
        return Err(restriction_error("not_found", None, kind));
    }
    if page.status >= 400 {
        return Err(format!("Pixeldrain returned HTTP {}", page.status));
    }
    parsed.map_err(|e| format!("Invalid JSON from Pixeldrain: {e}"))
}

fn file_from_json(host: &str, id: &str, info: &Value) -> Result<Extracted, String> {
    let avail = info["availability"].as_str().unwrap_or("");
    if !avail.is_empty() {
        return Err(restriction_error(avail, info["availability_message"].as_str(), "file"));
    }
    if info["can_download"].as_bool() == Some(false) {
        let msg = info["availability_message"].as_str().map(str::trim).filter(|s| !s.is_empty());
        return Err(match msg {
            Some(m) => format!("This Pixeldrain file cannot be downloaded: {m}"),
            None => "This Pixeldrain file cannot be downloaded".into(),
        });
    }
    let name = info["name"].as_str().map(str::trim).filter(|s| !s.is_empty()).unwrap_or(id).to_string();
    let mime_type = info["mime_type"].as_str().unwrap_or("");
    let ext = ext_from_name(&name)
        .or_else(|| ext_from_mime(mime_type).map(str::to_string))
        .unwrap_or_else(|| "bin".into());
    let (vcodec, acodec) = media_kind(mime_type, &ext);
    let format = Format {
        id: "original".into(),
        url: format!("https://{host}/api/file/{id}?download"),
        protocol: Protocol::Https,
        ext,
        vcodec,
        acodec,
        height: None,
        fps: None,
        bitrate: None,
        filesize: info["size"].as_u64(),
        language: None,
        preferred: true,
        animated_gif: false,
        headers: vec![],
    };
    let thumbnail = info["thumbnail_href"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|href| {
            if href.starts_with("http://") || href.starts_with("https://") {
                href.to_string()
            } else if href.starts_with('/') {
                format!("https://{host}/api{href}")
            } else {
                format!("https://{host}/api/{href}")
            }
        });
    Ok(Extracted::Media(Media {
        id: id.to_string(),
        title: name.clone(),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: format!("https://{host}/u/{id}"),
        thumbnail,
        formats: vec![format],
        subtitles: vec![],
        filename: Some(name), live: false,
    }))
}

fn list_from_json(host: &str, id: &str, data: &Value) -> Result<Extracted, String> {
    let title = data["title"].as_str().map(str::trim).filter(|s| !s.is_empty()).unwrap_or(id).to_string();
    let files = data["files"].as_array().ok_or("This Pixeldrain list has no files")?;
    let entries: Vec<PlaylistEntry> = files
        .iter()
        .filter_map(|f| {
            let fid = f["id"].as_str().filter(|s| valid_id(s))?;
            let name = f["name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
            Some(PlaylistEntry { kind: None,
                url: format!("https://{host}/u/{fid}"),
                title: name,
                thumbnail: None,
                duration: None,
            })
        })
        .collect();
    if entries.is_empty() {
        return Err("This Pixeldrain list has no files".into());
    }
    Ok(Extracted::Playlist(Playlist {
        id: id.to_string(),
        title,
        extractor: NAME.into(),
        entries,
        thumbnail: None,
    }))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (host, kind, id) =
        link_ref(url).ok_or("Unsupported Pixeldrain link: expected pixeldrain.com/u/<id>, /l/<id>, or /api/file/<id>")?;
    match kind {
        Kind::File => {
            let info = get_api_json(http, &format!("https://{host}/api/file/{id}/info"), "file")?;
            file_from_json(host, &id, &info)
        }
        Kind::List => {
            let data = get_api_json(http, &format!("https://{host}/api/list/{id}"), "list")?;
            list_from_json(host, &id, &data)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn links() {
        assert_eq!(link_ref("https://pixeldrain.com/u/VFjemoqC"), Some(("pixeldrain.com", Kind::File, "VFjemoqC".into())));
        assert_eq!(link_ref("https://www.pixeldrain.com/u/VFjemoqC/"), Some(("pixeldrain.com", Kind::File, "VFjemoqC".into())));
        assert_eq!(link_ref("https://pixeldrain.net/u/VFjemoqC?embed"), Some(("pixeldrain.net", Kind::File, "VFjemoqC".into())));
        assert_eq!(link_ref("https://pixeldrain.com/api/file/VFjemoqC"), Some(("pixeldrain.com", Kind::File, "VFjemoqC".into())));
        assert_eq!(link_ref("https://pixeldrain.com/api/file/VFjemoqC/info"), Some(("pixeldrain.com", Kind::File, "VFjemoqC".into())));
        assert_eq!(link_ref("https://pixeldrain.com/api/file/VFjemoqC?download"), Some(("pixeldrain.com", Kind::File, "VFjemoqC".into())));
        assert_eq!(link_ref("https://pixeldrain.com/l/L8bhwx"), Some(("pixeldrain.com", Kind::List, "L8bhwx".into())));
        assert_eq!(link_ref("https://pixeldrain.com/api/list/L8bhwx"), Some(("pixeldrain.com", Kind::List, "L8bhwx".into())));
        assert_eq!(link_ref("https://pixeldrain.com/"), None);
        assert_eq!(link_ref("https://pixeldrain.com/u/"), None);
        assert_eq!(link_ref("https://pixeldrain.com/u/a,b"), None);
        assert_eq!(link_ref("https://pixeldrain.com/u/VFjemoqC/extra"), None);
        assert_eq!(link_ref("https://example.com/u/VFjemoqC"), None);
    }

    #[test]
    fn file_types_and_filenames() {
        let video = json!({
            "success": true,
            "id": "VFjemoqC",
            "name": "youtube-dl_test_video.MP4",
            "size": 1828366,
            "mime_type": "video/mp4",
            "date_upload": "2023-06-09T00:42:01.728Z",
            "thumbnail_href": "/file/VFjemoqC/thumbnail",
            "availability": "",
            "can_download": true
        });
        let Extracted::Media(m) = file_from_json("pixeldrain.com", "VFjemoqC", &video).unwrap() else {
            panic!("expected Media");
        };
        assert_eq!(m.filename.as_deref(), Some("youtube-dl_test_video.MP4"));
        assert_eq!(m.title, "youtube-dl_test_video.MP4");
        assert_eq!(m.webpage_url, "https://pixeldrain.com/u/VFjemoqC");
        assert_eq!(m.thumbnail.as_deref(), Some("https://pixeldrain.com/api/file/VFjemoqC/thumbnail"));
        assert_eq!(m.formats[0].url, "https://pixeldrain.com/api/file/VFjemoqC?download");
        assert_eq!(m.formats[0].ext, "mp4");
        assert_eq!(m.formats[0].filesize, Some(1828366));
        assert_eq!(m.formats[0].vcodec.as_deref(), Some("unknown"));
        assert_eq!(m.formats[0].acodec.as_deref(), Some("unknown"));

        let audio = json!({
            "id": "_SqVWi",
            "name": "01 Holy Wars.mp3",
            "size": 123456,
            "mime_type": "audio/mpeg",
            "availability": "",
            "can_download": true
        });
        let Extracted::Media(a) = file_from_json("pixeldrain.com", "_SqVWi", &audio).unwrap() else {
            panic!("expected Media");
        };
        assert_eq!(a.filename.as_deref(), Some("01 Holy Wars.mp3"));
        assert_eq!(a.formats[0].ext, "mp3");
        assert_eq!(a.formats[0].vcodec, None);
        assert_eq!(a.formats[0].acodec.as_deref(), Some("unknown"));

        let archive = json!({
            "id": "AbCd1234",
            "name": "backup.tar.gz",
            "size": 4096,
            "mime_type": "application/gzip",
            "availability": "",
            "can_download": true
        });
        let Extracted::Media(d) = file_from_json("pixeldrain.com", "AbCd1234", &archive).unwrap() else {
            panic!("expected Media");
        };
        assert_eq!(d.filename.as_deref(), Some("backup.tar.gz"));
        assert_eq!(d.formats[0].ext, "gz");
        assert_eq!(d.formats[0].vcodec, None);
        assert_eq!(d.formats[0].acodec, None);
    }

    #[test]
    fn captcha_and_rate_limit_errors() {
        let captcha = json!({
            "id": "VFjemoqC",
            "name": "test.mp4",
            "availability": "file_rate_limited_captcha_required",
            "availability_message": "Hotlinking was detected",
            "can_download": false
        });
        let err = file_from_json("pixeldrain.com", "VFjemoqC", &captcha).unwrap_err();
        assert!(err.to_ascii_lowercase().contains("captcha"), "{err}");

        let limit = restriction_error("ip_rate_limit_reached", None, "file");
        assert!(limit.to_ascii_lowercase().contains("rate-limited"), "{limit}");
    }

    #[test]
    fn playlists() {
        let list = json!({
            "success": true,
            "id": "L8bhwx",
            "title": "Rust in Peace",
            "files": [
                {"id": "_SqVWi", "name": "01 Holy Wars.mp3", "size": 123456},
                {"id": "RKwgZb", "name": "02 Hangar 18.mp3", "size": 234567}
            ]
        });
        let Extracted::Playlist(p) = list_from_json("pixeldrain.com", "L8bhwx", &list).unwrap() else {
            panic!("expected Playlist");
        };
        assert_eq!(p.id, "L8bhwx");
        assert_eq!(p.title, "Rust in Peace");
        assert_eq!(p.entries.len(), 2);
        assert_eq!(p.entries[0].url, "https://pixeldrain.com/u/_SqVWi");
        assert_eq!(p.entries[0].title.as_deref(), Some("01 Holy Wars.mp3"));
        assert_eq!(p.entries[1].url, "https://pixeldrain.com/u/RKwgZb");
        assert_eq!(p.entries[1].title.as_deref(), Some("02 Hangar 18.mp3"));
    }
}
