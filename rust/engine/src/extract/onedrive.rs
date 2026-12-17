//! OneDrive and SharePoint public share links.
//!
//! Personal (`1drv.ms/<x>/s!<token>`, `1drv.ms/<x>/c/<cid>/<token>`, `onedrive.live.com/?cid=&resid=&authkey=`,
//! `onedrive.live.com/embed?…`): the share URL is encoded as a sharing token (`u!` + unpadded base64url, as in
//! Microsoft Graph's shares docs) and resolved at `api.onedrive.com/v1.0/shares/<token>/driveItem`. That answer
//! carries the name, size, MIME type and a direct `@content.downloadUrl`. A folder lists its first page of files.
//! Business (`<tenant>.sharepoint.com/:v:/g/personal/…`, `/:f:/`, …): the share page sets a per-visitor guest
//! cookie (FedAuth), and the file is then served from the link's `download=1` form with that cookie.
//! Sign-in links fail with a clear error. No login, cookie jar or user data is used.
//!
//! Independent implementation. Microsoft Graph's sharing-URL encoding (shares-get docs) and yt-dlp's
//! `sharepoint.py` (Unlicense, read for the business link shape; it reads the page's `g_fileInfo` instead)
//! were used as references.
//! Verified live on 2026-12-15: the business link `https://lut-my.sharepoint.com/:v:/g/personal/juha_eerola_student_lab_fi/EUrAmrktb4ZMhUcY9J2PqMEBD_9x_l0DyYWVgAvp-TTOMw?e=ZpQOOw`.
//! Its share page answered 302 and set FedAuth. `download=1` with that cookie answered 206 `video/mp4`
//! (10644750 bytes), and without it 403. Personal links: UNVERIFIED. The sample links in yt-dlp issue #3895 and in
//! stehefan/onedrive-downloader answered 404 or 500, and no working public personal share link was found.

use super::generic;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol};
use serde_json::Value;

pub const NAME: &str = "onedrive";

const API: &str = "https://api.onedrive.com/v1.0/shares";
const SIGN_IN: &str = "This OneDrive link needs sign-in: only public share links are supported";

pub fn matches(host: &str) -> bool {
    matches!(host, "1drv.ms" | "onedrive.live.com") || host.ends_with(".sharepoint.com")
}

/// `:v:`, `:u:`, `:f:` … as the first path segment of a SharePoint share link.
fn is_sharepoint_share(path: &str) -> bool {
    path.strip_prefix('/')
        .and_then(|p| p.split('/').next())
        .is_some_and(|s| s.len() == 3 && s.starts_with(':') && s.ends_with(':') && s.as_bytes()[1].is_ascii_lowercase())
}

/// The file name in a URL's last path segment, percent-decoded.
fn name_from_url(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let last = u.path_segments()?.next_back()?;
    let decoded = url::form_urlencoded::parse(format!("x={}", last.replace('+', "%2B")).as_bytes()).next()?.1.into_owned();
    (!decoded.is_empty()).then_some(decoded)
}

/// The share URL a link stands for. `onedrive.live.com/…?redeem=<base64 share URL>` carries the original.
fn share_url(url: &str) -> String {
    let Ok(u) = url::Url::parse(url) else { return url.to_string() };
    let redeem = u.query_pairs().find(|(k, _)| k == "redeem").map(|(_, v)| v.into_owned());
    redeem
        .and_then(|r| base64_decode(&r.replace(' ', "+")))
        .and_then(|b| String::from_utf8(b).ok())
        .filter(|s| s.starts_with("https://"))
        .unwrap_or_else(|| url.to_string())
}

/// Graph's sharing token: `u!` + the URL in unpadded base64url.
fn sharing_token(share: &str) -> String {
    format!("u!{}", base64_encode(share.as_bytes()).trim_end_matches('=').replace('/', "_").replace('+', "-"))
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i as u32)));
        for i in 0..4u32 {
            if i as usize <= chunk.len() {
                out.push(B64[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Standard or URL-safe base64, padding optional; `None` on any other character.
fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0u32);
    for c in s.bytes().take_while(|&c| c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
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
    Some(out)
}

/// Codec markers as generic.rs gives a direct file: by MIME type, else by extension.
fn codecs(mime: &str, ext: &str) -> (Option<String>, Option<String>) {
    let kind = mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    let video = kind.starts_with("video/") || (!kind.starts_with("audio/") && matches!(ext, "mp4" | "webm" | "mkv" | "mov" | "ts" | "m4v" | "3gp"));
    let audio = kind.starts_with("audio/") || matches!(ext, "mp3" | "m4a" | "ogg" | "opus" | "weba" | "flac" | "wav" | "aac");
    let v = video.then(|| "unknown".to_string());
    let a = audio.then(|| "unknown".to_string());
    (v, a)
}

/// Extension from the name, else from the MIME type, else `bin`.
fn ext_of(name: &str, mime: &str) -> String {
    let e = ytdlp_utils::determine_ext(name, "");
    if !e.is_empty() {
        return e;
    }
    match ytdlp_utils::mimetype2ext(mime) {
        e if e.is_empty() => "bin".into(),
        e => e,
    }
}

fn source_format(url: &str, ext: &str, mime: &str, size: Option<u64>, headers: Vec<(String, String)>) -> Format {
    let (vcodec, acodec) = codecs(mime, ext);
    Format {
        id: "source".into(),
        url: url.into(),
        protocol: Protocol::Https,
        ext: ext.into(),
        vcodec,
        acodec,
        height: None,
        fps: None,
        bitrate: None,
        filesize: size,
        language: None,
        preferred: true,
        animated_gif: false,
        headers,
    }
}

fn stem(name: &str) -> String {
    name.rsplit_once('.').map_or(name, |(s, _)| s).to_string()
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let u = url::Url::parse(url).map_err(|_| "Unsupported OneDrive link".to_string())?;
    if u.host_str().is_some_and(|h| h.ends_with(".sharepoint.com")) {
        if is_sharepoint_share(u.path()) {
            return business(http, url);
        }
        // Direct files on SharePoint (…/file.pdf) are served as they are; other pages are not supported.
        if u.path_segments().and_then(|mut s| s.next_back()).is_some_and(|n| n.contains('.')) {
            return generic::extract(http, url, opts, 0);
        }
        return Err("Unsupported SharePoint link: expected a share link (…sharepoint.com/:v:/… or /:f:/…)".into());
    }
    personal(http, url)
}

/// A SharePoint share link: the share page's guest cookie, then the `download=1` form with it.
fn business(http: &Http, url: &str) -> Result<Extracted, String> {
    let not_file = "This SharePoint link did not serve the file: it may need sign-in, be removed, or not be shared publicly";
    let page = http.get(url, &[]).map_err(|e| format!("{not_file} ({e})"))?;
    if page.status >= 400 || page.final_url.contains("login.microsoftonline.com") {
        return Err(not_file.into());
    }
    let mut dl = url::Url::parse(url).map_err(|_| "Unsupported SharePoint link".to_string())?;
    let keep: Vec<(String, String)> = dl.query_pairs().filter(|(k, _)| k != "download").map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    dl.query_pairs_mut().clear().extend_pairs(keep).append_pair("download", "1");
    let cookie = vec![("Cookie".to_string(), page.cookies)];
    // A 1-byte range: the headers carry the type and total size without a download.
    let s = http.open(dl.as_str(), &cookie, Some((0, Some(0)))).map_err(|e| format!("{not_file} ({e})"))?;
    if s.status >= 400 || s.content_type.starts_with("text/html") {
        return Err(not_file.into());
    }
    let name = name_from_url(&s.final_url).ok_or(not_file)?;
    let ext = ext_of(&name, &s.content_type);
    let size = s.total.or(s.content_length);
    let format = source_format(dl.as_str(), &ext, &s.content_type, size, cookie);
    Ok(Extracted::Media(Media {
        id: name.clone(),
        title: stem(&name),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: None,
        formats: vec![format],
        subtitles: vec![],
        filename: Some(name), live: false,
    }))
}

/// One driveItem answer for a share token. `query` is `""` or `"?$expand=children"`.
fn item(http: &Http, token: &str, query: &str) -> Result<Value, String> {
    let page = http
        .get(&format!("{API}/{token}/driveItem{query}"), &[("Accept", "application/json")])
        .map_err(|e| format!("This OneDrive link could not be loaded: {e}"))?;
    match page.status {
        200..=299 => serde_json::from_str(&page.body).map_err(|_| "OneDrive sent an unreadable answer for this link".to_string()),
        401 | 403 => Err(SIGN_IN.into()),
        404 => Err("This OneDrive link was not found: it may have been removed or is not shared publicly".into()),
        s => Err(format!("OneDrive could not load this link (HTTP {s})")),
    }
}

fn personal(http: &Http, url: &str) -> Result<Extracted, String> {
    let token = sharing_token(&share_url(url));
    let first = item(http, &token, "")?;
    let id = first["id"].as_str().unwrap_or("onedrive").to_string();
    if first["folder"].is_object() {
        // shortcut: the API's first page of children only, subfolders not expanded, no @odata.nextLink paging;
        // upgrade when large folders or nested folders matter.
        let folder = item(http, &token, "?$expand=children")?;
        // shortcut: each entry is its short-lived @content.downloadUrl, so a long-queued playlist can see expired links.
        let entries: Vec<PlaylistEntry> = folder["children"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["file"].is_object())
            .filter_map(|c| {
                Some(PlaylistEntry { kind: None, url: c["@content.downloadUrl"].as_str()?.to_string(), title: c["name"].as_str().map(str::to_string), thumbnail: None, duration: None })
            })
            .collect();
        if entries.is_empty() {
            return Err("This OneDrive folder has no downloadable files (subfolders are not expanded)".into());
        }
        return Ok(Extracted::Playlist(Playlist { id, title: first["name"].as_str().unwrap_or("OneDrive folder").to_string(), extractor: NAME.into(), entries, thumbnail: None }));
    }
    let name = first["name"].as_str().filter(|n| !n.is_empty()).ok_or("OneDrive gave no name for this link")?.to_string();
    let mime = first["file"]["mimeType"].as_str().unwrap_or("");
    let src = first["@content.downloadUrl"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("OneDrive gave no download link for this item: it is not a file, or it is not shared for download")?;
    let ext = ext_of(&name, mime);
    let format = source_format(src, &ext, mime, first["size"].as_u64(), vec![]);
    Ok(Extracted::Media(Media {
        id,
        title: stem(&name),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: None,
        formats: vec![format],
        subtitles: vec![],
        filename: Some(name), live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{base64_decode, base64_encode, is_sharepoint_share, name_from_url, share_url, sharing_token};

    #[test]
    fn token() {
        // Test vector from the shell: the encoding of the 1drv.ms URL, unpadded, with `u!` in front.
        assert_eq!(sharing_token("https://1drv.ms/v/s!vyaqZ_aKHxfQs28nmqVmkFgid2QACZ"), "u!aHR0cHM6Ly8xZHJ2Lm1zL3YvcyF2eWFxWl9hS0h4ZlFzMjhubXFWbWtGZ2lkMlFBQ1o");
        assert!(!sharing_token("https://1drv.ms/x/s!?>").contains(['+', '/', '=']));
    }

    #[test]
    fn base64_round_trip() {
        for s in ["", "a", "ab", "abc", "abcd", "https://1drv.ms/u/s!~~??//"] {
            assert_eq!(base64_decode(&base64_encode(s.as_bytes())).as_deref(), Some(s.as_bytes()));
        }
        assert_eq!(base64_decode("aGk"), Some(b"hi".to_vec()));
        assert_eq!(base64_decode("a$"), None);
    }

    #[test]
    fn redeem_links_carry_the_share_url() {
        let live = "https://onedrive.live.com/?id=%2Fpersonal%2F6cc441a388050dfd%2FDocuments%2FPFV4%2E8%2E0%2E0%2Ezip&redeem=aHR0cHM6Ly8xZHJ2Lm1zL3UvYy82Y2M0NDFhMzg4MDUwZGZkL0lRQlZZYlMtQmpmc1E1RzNpVldKSW5YLUFZODE1SThhMTJYRG5ObVFMNUVqT01zP2U9cVlDb0Z5";
        assert_eq!(share_url(live), "https://1drv.ms/u/c/6cc441a388050dfd/IQBVYbS-BjfsQ5G3iVWJInX-AY815I8a12XDnNmQL5EjOMs?e=qYCoFy");
        assert_eq!(share_url("https://onedrive.live.com/embed?cid=1&resid=2&authkey=3"), "https://onedrive.live.com/embed?cid=1&resid=2&authkey=3");
    }

    #[test]
    fn sharepoint_shapes() {
        assert!(is_sharepoint_share("/:v:/g/personal/juha_eerola_student_lab_fi/EUrAmrktb4ZMhUcY9J2PqMEBD_9x_l0DyYWVgAvp-TTOMw"));
        assert!(is_sharepoint_share("/:f:/s/team/abc"));
        assert!(!is_sharepoint_share("/sites/team/Shared%20Documents/file.pdf"));
        assert!(!is_sharepoint_share("/:video:/x"));
    }

    #[test]
    fn names() {
        assert_eq!(name_from_url("https://lut-my.sharepoint.com/personal/x/Documents/M-DL/CmvpJST.mp4?ga=1").as_deref(), Some("CmvpJST.mp4"));
        assert_eq!(name_from_url("https://h.example/a/My%20File%2B1.mp4").as_deref(), Some("My File+1.mp4"));
    }

    #[test]
    fn routing() {
        use crate::extract::site_for;
        assert_eq!(site_for("https://1drv.ms/v/s!vyaqZ_aKHxfQs28nmqVmkFgid2QACZ"), Some("onedrive"));
        assert_eq!(site_for("https://onedrive.live.com/embed?cid=1&resid=2&authkey=3"), Some("onedrive"));
        assert_eq!(site_for("https://lut-my.sharepoint.com/:v:/g/personal/x/EUrA?e=ZpQ"), Some("onedrive"));
        // Download hosts of the API's answers are not share links: they go to the generic extractor.
        assert_eq!(site_for("https://public.bn.files.1drv.com/y0pX/file.mp4"), Some("generic"));
    }
}
