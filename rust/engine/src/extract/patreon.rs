//! Patreon posts (`patreon.com/posts/<slug>-<id>`, `/<creator>/posts/<id>`, `/creation?hid=<id>`)
//! that a logged-out visitor can view: the post's own video (a Mux HLS stream), audio and
//! attachments, media placed inside the post text, and an embedded player of another site
//! (handed to that site's extractor). Posts for patrons only fail with that reason; posts with
//! only images or documents fail with a no-media error. Creator pages are not supported.
//!
//! Independent implementation; yt-dlp's `patreon.py` (Unlicense) was read for the API query and
//! the shapes of `post_file`, `included` media and `data-media-id`, without its cookie and
//! mobile-app paths. A post with several media becomes a playlist of direct media URLs.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::{determine_ext, mimetype2ext, KNOWN_EXTENSIONS};

pub const NAME: &str = "patreon";

const REFERER: (&str, &str) = ("Referer", "https://www.patreon.com/");

static PATH_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:[^/]+/)?posts/(?:[\w-]+-)?(\d+)/?$").expect("valid regex"));
static MEDIA_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"data-media-id="(\d+)""#).expect("valid regex"));

pub fn matches(host: &str) -> bool {
    matches!(host, "patreon.com" | "www.patreon.com")
}

fn post_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    if u.path().trim_end_matches('/') == "/creation" {
        return u.query_pairs().find(|(k, _)| k == "hid").map(|(_, v)| v.into_owned()).filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()));
    }
    PATH_ID.captures(u.path()).map(|c| c[1].to_string())
}

/// One piece of media in a post.
#[derive(Debug, PartialEq)]
enum Item {
    /// Another site's player: its own extractor takes over.
    Embed(String),
    /// A progressive file.
    File { url: String, ext: String, size: Option<u64>, name: Option<String> },
    /// A Mux HLS master.
    Hls(String),
}

impl Item {
    fn url(&self) -> &str {
        match self {
            Item::Embed(u) | Item::Hls(u) | Item::File { url: u, .. } => u,
        }
    }
}

fn https(v: &Value) -> Option<String> {
    v.as_str().filter(|u| u.starts_with("https://")).map(str::to_string)
}

fn known(ext: &str) -> bool {
    ext != "m3u8" && KNOWN_EXTENSIONS.contains(&ext)
}

/// A `media` record (API `included` entry or `/api/media/<id>`): HLS playback, else the download.
fn media_item(a: &Value) -> Option<Item> {
    let ext = mimetype2ext(a["mimetype"].as_str().unwrap_or(""));
    let playback = https(&a["display"]["url"]).or_else(|| https(&a["display"]["viewer_playback_data"]["url"]));
    if ext == "m3u8" {
        return playback.map(Item::Hls);
    }
    // No size means the file is unavailable (yt-dlp issue 4608).
    let size = a["size_bytes"].as_u64()?;
    let url = https(&a["download_url"])?;
    known(&ext).then(|| Item::File { url, ext, size: Some(size), name: a["file_name"].as_str().map(str::to_string) })
}

/// Everything playable in the `posts/<id>` answer, with the media ids already covered.
fn items(post: &Value) -> (Vec<Item>, Vec<String>) {
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for inc in post["included"].as_array().into_iter().flatten().filter(|i| i["type"] == "media") {
        out.extend(media_item(&inc["attributes"]));
        seen.extend(inc["id"].as_str().map(str::to_string));
    }
    let a = &post["data"]["attributes"];
    if let Some(e) = https(&a["embed"]["url"]) {
        out.push(Item::Embed(e));
    }
    let pf = &a["post_file"];
    if pf.is_object() {
        let url = pf["url"].as_str().unwrap_or("");
        let ext = determine_ext(pf["name"].as_str().unwrap_or(""), "");
        if known(&ext) && url.starts_with("https://") {
            out.push(Item::File { url: url.into(), ext, size: None, name: None });
        } else if (pf["name"] == "video" || determine_ext(url, "") == "m3u8") && url.starts_with("https://") {
            out.push(Item::Hls(url.into()));
        }
        seen.extend(pf["media_id"].as_u64().map(|n| n.to_string()));
    }
    (out, seen)
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let id = post_id(url).ok_or("Unsupported Patreon link: expected patreon.com/posts/<title>-<id> (creator pages are not supported)")?;
    let api = format!(
        "https://www.patreon.com/api/posts/{id}?json-api-version=1.0&json-api-use-default-includes=false&include=audio,user,campaign,attachments_media\
         &fields[media]=download_url,mimetype,size_bytes,file_name,display&fields[user]=full_name&fields[campaign]=name\
         &fields[post]=content,embed,image,post_file,title,current_user_can_view"
    );
    let post = http.get_json(&api, &[("Accept", "application/json")]).map_err(|e| format!("Patreon post not found or not public ({e})"))?;
    let (mut found, seen) = items(&post);
    // Media placed inside the post text and not listed above.
    let content = post["data"]["attributes"]["content"].as_str().unwrap_or("");
    for m in MEDIA_ID.captures_iter(content).map(|c| c[1].to_string()).filter(|m| !seen.contains(m)) {
        if let Ok(r) = http.get_json(&format!("https://www.patreon.com/api/media/{m}?json-api-version=1.0"), &[("Accept", "application/json")]) {
            found.extend(media_item(&r["data"]["attributes"]));
        }
    }
    if found.is_empty() {
        return Err(if post["data"]["attributes"]["current_user_can_view"] == false {
            "This Patreon post is for patrons only (no sign-in access)".into()
        } else {
            "No video, audio or downloadable file in this Patreon post".into()
        });
    }
    let a = &post["data"]["attributes"];
    let title = a["title"].as_str().map(str::trim).filter(|t| !t.is_empty()).unwrap_or("Patreon post").to_string();
    if let [Item::Embed(e)] = found.as_slice() {
        return super::extract(http, e, opts);
    }
    if found.len() > 1 {
        return Ok(Extracted::Playlist(Playlist {
            id,
            title,
            extractor: NAME.into(),
            entries: found
                .iter()
                .map(|i| PlaylistEntry { kind: None, url: i.url().to_string(), title: if let Item::File { name, .. } = i { name.clone() } else { None }, thumbnail: None, duration: None })
                .collect(),
                thumbnail: None,
        }));
    }
    let uploader = post["included"].as_array().into_iter().flatten().find(|i| i["type"] == "user").and_then(|u| u["attributes"]["full_name"].as_str()).map(str::to_string);
    let format = match &found[0] {
        Item::Hls(u) => {
            let mut f = hls_format(u);
            f.headers.push((REFERER.0.into(), REFERER.1.into()));
            f
        }
        Item::File { url, ext, size, .. } => {
            let mut f = file_format(ext, url, ext);
            f.filesize = *size;
            f
        }
        Item::Embed(_) => unreachable!("a lone embed returned above"),
    };
    Ok(Extracted::Media(Media {
        id,
        title,
        uploader,
        duration: a["post_file"]["full_content_duration"].as_f64().filter(|d| *d > 0.0).map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: https(&a["image"]["large_url"]).or_else(|| https(&a["image"]["url"])),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{items, matches, media_item, post_id, Item};
    use serde_json::json;

    #[test]
    fn links() {
        assert!(matches("www.patreon.com") && !matches("patreon.com.evil.example"));
        assert_eq!(post_id("http://www.patreon.com/creation?hid=743933").as_deref(), Some("743933"));
        assert_eq!(post_id("https://www.patreon.com/Insanimate/posts/meatcanyon-in-142663524").as_deref(), Some("142663524"));
        assert_eq!(post_id("https://www.patreon.com/posts/142663524").as_deref(), Some("142663524"));
        assert_eq!(post_id("https://www.patreon.com/Insanimate"), None);
        assert_eq!(post_id("https://www.patreon.com/creation?hid=x"), None);
    }

    #[test]
    fn mux_video_post() {
        let post = json!({"data": {"attributes": {"post_file": {"url": "https://stream.mux.com/abc.m3u8?token=t", "media_id": 55, "name": "video"}}}, "included": [{"type": "user", "id": "1", "attributes": {}}]});
        let (found, seen) = items(&post);
        assert_eq!(found, vec![Item::Hls("https://stream.mux.com/abc.m3u8?token=t".into())]);
        assert_eq!(seen, vec!["55".to_string()]);
    }

    #[test]
    fn audio_attachment_and_embed() {
        let post = json!({
            "data": {"attributes": {"embed": {"url": "https://www.youtube.com/watch?v=abc"}, "post_file": {"url": "https://c10.patreonusercontent.com/x/1.jpg", "name": "1.jpg"}}},
            "included": [
                {"type": "media", "id": "7", "attributes": {"download_url": "https://c10.patreonusercontent.com/a.mp3?t=1", "mimetype": "audio/mpeg", "size_bytes": 1234, "file_name": "ep.mp3"}},
                {"type": "media", "id": "8", "attributes": {"download_url": "https://c10.patreonusercontent.com/b.mp3", "mimetype": "audio/mpeg", "size_bytes": null}},
                {"type": "media", "id": "9", "attributes": {"download_url": "https://c10.patreonusercontent.com/c.png", "mimetype": "image/png", "size_bytes": 5}}
            ]
        });
        let (found, seen) = items(&post);
        assert_eq!(
            found,
            vec![
                Item::File { url: "https://c10.patreonusercontent.com/a.mp3?t=1".into(), ext: "mp3".into(), size: Some(1234), name: Some("ep.mp3".into()) },
                Item::Embed("https://www.youtube.com/watch?v=abc".into()),
            ]
        );
        assert_eq!(seen, vec!["7", "8", "9"]);
    }

    #[test]
    fn media_api_record_with_hls_playback() {
        let a = json!({"mimetype": "application/x-mpegURL", "display": {"url": "https://stream.mux.com/z.m3u8?token=t"}});
        assert_eq!(media_item(&a), Some(Item::Hls("https://stream.mux.com/z.m3u8?token=t".into())));
        assert_eq!(media_item(&json!({"mimetype": "application/x-mpegURL"})), None);
    }
}
