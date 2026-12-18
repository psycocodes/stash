//! Tenor GIF pages (`tenor.com/view/<slug>-<id>`, `tenor.com/<lang>/view/<slug>-<id>`) and
//! direct media links (`media.tenor.com/<key>/<name>.gif|.mp4`).
//!
//! View pages embed their rendition map in `<script id="store-cache" type="text/x-cache">`
//! under `gifs.byId.<id>.results[0].media_formats` (with `og:video` / `og:image` meta tags as
//! fallback), requiring no API key. Direct `media*.tenor.com` links are returned as progressive
//! file formats without an extra page fetch.
//!
//! Independent implementation; yt-dlp has no Tenor extractor, so this was written directly from
//! live Tenor pages. Verified live on 2026-12-15 against
//! `https://tenor.com/view/go-for-it-you-can-do-it-encourage-do-it-gif-14006408` and
//! `https://tenor.com/en-GB/view/rouseysky-grinch-hate-gif-16642249660990352576`: `store-cache`
//! returned `mp4` / `tinymp4` / `gif` / `gifpreview`, the MP4 answered `206` to `-r 0-1000`
//! (`200` on `HEAD`), `gifpreview` answered `200` on `HEAD`, and `media1.tenor.com` served the
//! full GIF (`200` on `-r 0-1000`, though `HEAD` returned `404`).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "tenor";

static STORE_CACHE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<script\b[^>]*\bid\s*=\s*["']store-cache["'][^>]*>(.*?)</script>"#).unwrap());
static META_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<meta\b[^>]*>"#).unwrap());
static META_KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)\b(?:property|name)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());
static META_CONTENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)\bcontent\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());

fn is_media_host(host: &str) -> bool {
    host == "c.tenor.com"
        || host
            .strip_prefix("media")
            .and_then(|s| s.strip_suffix(".tenor.com"))
            .is_some_and(|n| n.is_empty() || n.bytes().all(|b| b.is_ascii_digit()))
}

pub fn matches(host: &str) -> bool {
    matches!(host, "tenor.com" | "www.tenor.com") || is_media_host(host)
}

fn is_lang_segment(s: &str) -> bool {
    !s.is_empty() && s != "view" && s.len() <= 10 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Numeric GIF id from `tenor.com/view/<slug>-<id>` or `tenor.com/<lang>/view/<slug>-<id>`.
pub fn view_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches!(host.as_str(), "tenor.com" | "www.tenor.com") {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let slug = match segs.as_slice() {
        ["view", slug] => *slug,
        [lang, "view", slug] if is_lang_segment(lang) => *slug,
        _ => return None,
    };
    let id = slug.rsplit('-').next()?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

/// `(id, title, ext)` for direct media CDN links (`media.tenor.com/<key>/<name>.gif|.mp4`).
pub fn direct_media_ref(url: &str) -> Option<(String, String, String)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !is_media_host(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    if segs.len() < 2 {
        return None;
    }
    let file = segs.last()?;
    let (stem, raw_ext) = file.rsplit_once('.')?;
    let ext = raw_ext.to_ascii_lowercase();
    if stem.is_empty() || !matches!(ext.as_str(), "gif" | "mp4" | "webm" | "webp" | "png" | "jpg" | "jpeg") {
        return None;
    }
    let id = segs[segs.len() - 2].to_string();
    Some((id, stem.to_string(), ext))
}

fn dims_height(v: &Value) -> Option<u32> {
    v.pointer("/dims/1").and_then(Value::as_u64).map(|h| h as u32)
}

fn parse_store_cache(html: &str, id: &str, webpage_url: &str) -> Option<Media> {
    let cap = STORE_CACHE.captures(html)?;
    let data: Value = serde_json::from_str(cap[1].trim()).ok()?;
    let by_id = data.pointer("/gifs/byId")?.as_object()?;
    let entry = by_id
        .get(id)
        .and_then(|e| e["results"].as_array()?.first())
        .or_else(|| by_id.values().find_map(|e| e["results"].as_array()?.first()))?;
    let mf = entry["media_formats"].as_object()?;
    let has_audio = entry["hasaudio"].as_bool().unwrap_or(false);

    let mut mp4s: Vec<Format> = Vec::new();
    let mut duration = None;
    for (key, v) in mf {
        let Some(src) = v["url"].as_str().filter(|s| !s.is_empty()) else { continue };
        let is_mp4 = key == "mp4" || key.ends_with("mp4") || ytdlp_utils::determine_ext(src, "") == "mp4";
        if !is_mp4 || mp4s.iter().any(|f| f.url == src) {
            continue;
        }
        if !key.starts_with("looped") {
            // A looped rendition repeats the clip, so its duration is not the GIF's.
            duration = duration.or_else(|| v["duration"].as_f64().filter(|&d| d > 0.0).map(|d| d.round() as u64));
        }
        let mut f = file_format(key, src, "mp4");
        f.height = dims_height(v);
        f.filesize = v["size"].as_u64();
        if !has_audio {
            f.acodec = None;
        }
        mp4s.push(f);
    }
    // Sort ascending so `select::choose` (`max_by_key`) picks the largest / canonical `mp4` last.
    mp4s.sort_by_key(|f| (f.height.unwrap_or(0), f.id == "mp4", f.filesize.unwrap_or(0)));

    let mut formats = mp4s;
    if let Some(gif) = ["gif", "mediumgif", "tinygif"].iter().find_map(|k| mf.get(*k)) {
        if let Some(src) = gif["url"].as_str().filter(|s| !s.is_empty()) {
            duration = duration.or_else(|| gif["duration"].as_f64().filter(|&d| d > 0.0).map(|d| d.round() as u64));
            let ext = ytdlp_utils::determine_ext(src, "gif");
            let mut f = file_format("gif", src, &ext);
            f.height = dims_height(gif);
            f.filesize = gif["size"].as_u64();
            formats.push(f);
        }
    }
    if formats.is_empty() {
        return None;
    }

    let title = ["h1_title", "long_title", "title", "content_description"]
        .iter()
        .find_map(|k| entry[*k].as_str().map(str::trim).filter(|s| !s.is_empty()))
        .map(ytdlp_utils::unescape_html)
        .unwrap_or_else(|| format!("Tenor GIF {id}"));
    let uploader = entry
        .pointer("/user/username")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let thumbnail = mf
        .get("gifpreview")
        .or_else(|| mf.get("gif"))
        .and_then(|v| v["url"].as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    Some(Media {
        id: id.to_string(),
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url: webpage_url.to_string(),
        thumbnail,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    })
}

fn attr(re: &Regex, tag: &str) -> Option<String> {
    let c = re.captures(tag)?;
    c.get(1).or_else(|| c.get(2)).map(|m| ytdlp_utils::unescape_html(m.as_str()))
}

fn parse_og_tags(html: &str, id: &str, webpage_url: &str) -> Option<Media> {
    let mut formats: Vec<Format> = Vec::new();
    let mut pending_mp4: Option<usize> = None;
    let mut gif_idx: Option<usize> = None;
    let mut title: Option<String> = None;
    let mut thumbnail: Option<String> = None;

    for m in META_TAG.find_iter(html) {
        let tag = m.as_str();
        let (Some(k), Some(v)) = (attr(&META_KEY, tag), attr(&META_CONTENT, tag)) else { continue };
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        match k.to_ascii_lowercase().as_str() {
            "og:video" | "og:video:secure_url" | "og:video:url" | "twitter:player:stream" => {
                pending_mp4 = None;
                if ytdlp_utils::determine_ext(val, "") == "mp4" {
                    if let Some(pos) = formats.iter().position(|f| f.url == val) {
                        pending_mp4 = Some(pos);
                    } else {
                        let mp4_count = formats.iter().filter(|f| f.ext == "mp4").count();
                        let fid = if mp4_count == 0 { "mp4".into() } else { format!("mp4-{mp4_count}") };
                        let mut f = file_format(&fid, val, "mp4");
                        f.acodec = None;
                        formats.push(f);
                        pending_mp4 = Some(formats.len() - 1);
                    }
                }
            }
            "og:video:height" => {
                if let (Some(idx), Ok(h)) = (pending_mp4, val.parse::<u32>()) {
                    formats[idx].height = Some(h);
                }
            }
            "og:image" => {
                thumbnail.get_or_insert_with(|| val.to_string());
                let ext = ytdlp_utils::determine_ext(val, "");
                if ext == "gif" && !formats.iter().any(|f| f.url == val) {
                    formats.push(file_format("gif", val, "gif"));
                    gif_idx = Some(formats.len() - 1);
                }
            }
            "og:image:height" => {
                if let (Some(idx), Ok(h)) = (gif_idx, val.parse::<u32>()) {
                    formats[idx].height = Some(h);
                }
            }
            "og:title" | "twitter:title" => {
                title.get_or_insert_with(|| val.to_string());
            }
            _ => {}
        }
    }

    if formats.is_empty() {
        return None;
    }
    Some(Media {
        id: id.to_string(),
        title: title.unwrap_or_else(|| format!("Tenor GIF {id}")),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: webpage_url.to_string(),
        thumbnail,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    if let Some((id, title, ext)) = direct_media_ref(url) {
        return Ok(Extracted::Media(Media {
            id,
            title,
            uploader: None,
            duration: None,
            extractor: NAME.into(),
            webpage_url: url.into(),
            thumbnail: None,
            formats: vec![file_format(&ext, url, &ext)],
            subtitles: vec![],
            filename: None, live: false,
        }));
    }
    let id = view_id(url)
        .ok_or("Unsupported Tenor link: expected tenor.com/view/<slug>-<id> or media.tenor.com/<key>/<name>.gif|.mp4")?;
    let page = http.get(url, &[])?;
    if page.status == 404 {
        return Err("This Tenor GIF was not found".into());
    }
    if page.status >= 400 {
        return Err(format!("Tenor says: HTTP {} for this page", page.status));
    }
    let media = parse_store_cache(&page.body, &id, url)
        .or_else(|| parse_og_tags(&page.body, &id, url))
        .ok_or("This Tenor page contained no GIF or video media")?;
    Ok(Extracted::Media(media))
}

#[cfg(test)]
mod tests {
    use super::{direct_media_ref, matches, parse_og_tags, parse_store_cache, view_id};

    #[test]
    fn hosts() {
        assert!(matches("tenor.com"));
        assert!(matches("www.tenor.com"));
        assert!(matches("media.tenor.com"));
        assert!(matches("media1.tenor.com"));
        assert!(matches("c.tenor.com"));
        assert!(!matches("nottenor.com"));
        assert!(!matches("tenor.example"));
    }

    #[test]
    fn view_urls() {
        assert_eq!(
            view_id("https://tenor.com/view/go-for-it-you-can-do-it-encourage-do-it-gif-14006408").as_deref(),
            Some("14006408")
        );
        assert_eq!(
            view_id("https://tenor.com/en-GB/view/rouseysky-grinch-hate-gif-16642249660990352576").as_deref(),
            Some("16642249660990352576")
        );
        assert_eq!(view_id("https://www.tenor.com/es/view/14006408/?utm=1").as_deref(), Some("14006408"));
        assert_eq!(view_id("https://tenor.com/search/cat-gifs"), None);
        assert_eq!(view_id("https://tenor.com/view/no-numeric-id"), None);
        assert_eq!(view_id("https://media.tenor.com/NII7Z9YQLsMAAAPo/go-for-it.mp4"), None);
    }

    #[test]
    fn direct_media_urls() {
        assert_eq!(
            direct_media_ref("https://media.tenor.com/NII7Z9YQLsMAAAPo/go-for-it-you-can-do-it.mp4"),
            Some(("NII7Z9YQLsMAAAPo".into(), "go-for-it-you-can-do-it".into(), "mp4".into()))
        );
        assert_eq!(
            direct_media_ref("https://media1.tenor.com/m/NII7Z9YQLsMAAAAC/go-for-it-you-can-do-it.gif"),
            Some(("NII7Z9YQLsMAAAAC".into(), "go-for-it-you-can-do-it".into(), "gif".into()))
        );
        assert_eq!(direct_media_ref("https://media.tenor.com/only-one.gif"), None);
        assert_eq!(direct_media_ref("https://tenor.com/view/go-for-it-gif-14006408"), None);
    }

    #[test]
    fn store_cache_formats() {
        let html = r#"
            <script id="store-cache" type="text/x-cache" nonce="abc">
            {"gifs":{"byId":{"14006408":{"results":[{
                "h1_title":"Go For It GIF",
                "hasaudio":false,
                "user":{"username":"sharriplaza"},
                "media_formats":{
                    "mp4":{"url":"https://media.tenor.com/k/x.mp4","dims":[450,290],"size":160870,"duration":1.5},
                    "loopedmp4":{"url":"https://media.tenor.com/k/xl.mp4","dims":[450,290],"size":320000,"duration":4.5},
                    "tinymp4":{"url":"https://media.tenor.com/k/xt.mp4","dims":[320,206],"size":107737,"duration":1.5},
                    "gif":{"url":"https://media1.tenor.com/m/k/x.gif","dims":[450,290],"size":2408838,"duration":1.5},
                    "gifpreview":{"url":"https://media.tenor.com/k/x.png","dims":[450,290],"size":78004}
                }
            }]}}}}
            </script>
        "#;
        let m = parse_store_cache(html, "14006408", "https://tenor.com/view/go-for-it-gif-14006408").unwrap();
        assert_eq!(m.title, "Go For It GIF");
        assert_eq!(m.uploader.as_deref(), Some("sharriplaza"));
        assert_eq!(m.duration, Some(2));
        assert_eq!(m.thumbnail.as_deref(), Some("https://media.tenor.com/k/x.png"));
        let ids: Vec<&str> = m.formats.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["tinymp4", "loopedmp4", "mp4", "gif"]);
        assert_eq!(m.formats[0].height, Some(206));
        assert_eq!(m.formats[2].height, Some(290));
        assert_eq!(m.formats[2].acodec, None);
        assert_eq!(m.formats[3].ext, "gif");
        assert_eq!(m.formats[3].vcodec, None);
    }

    #[test]
    fn og_fallback_formats() {
        let html = r#"
            <meta property="og:title" content="Go For It &amp; Win">
            <meta property="og:image" content="https://media1.tenor.com/m/k/x.gif">
            <meta property="og:image:height" content="290">
            <meta property="og:video" content="https://media.tenor.com/k/x.mp4">
            <meta property="og:video:height" content="290">
            <meta property="og:video" content="https://media.tenor.com/k/x.webm">
        "#;
        let m = parse_og_tags(html, "14006408", "https://tenor.com/view/go-for-it-gif-14006408").unwrap();
        assert_eq!(m.title, "Go For It & Win");
        assert_eq!(m.formats.len(), 2);
        assert_eq!(m.formats[0].ext, "gif");
        assert_eq!(m.formats[0].height, Some(290));
        assert_eq!(m.formats[1].ext, "mp4");
        assert_eq!(m.formats[1].height, Some(290));
    }
}
