//! Giphy GIFs and Clips (`giphy.com/gifs/<slug>-<id>`, `giphy.com/clips/<slug>-<id>`,
//! `giphy.com/embed/<id>`, `media.giphy.com/media/<id>/...` including `media0`–`media4`, and
//! `i.giphy.com/<id>.gif`).
//!
//! Reads the public page without an API key: extracts the `gif` object from Next.js's embedded
//! RSC payload (`self.__next_f.push`), falling back to Open Graph `<meta>` tags, and probing
//! `https://media.giphy.com/media/<id>/giphy.mp4` (and `giphy.gif`) with a 1-byte range request
//! if the page yields no media. Clips include audio-enabled MP4/MOV renditions from
//! `video.assets` alongside the silent `images` MP4 renditions and the original GIF file.
//!
//! Independent implementation (yt-dlp has no `giphy.py`). Verified live on 2026-12-15:
//! - GIF `https://giphy.com/gifs/oskouioskoui-lotr-gifscapade-l49FqlUguNsGDNCGk` (plus slugless
//!   `/gifs/l49FqlUguNsGDNCGk` -> 308, and `https://i.giphy.com/l49FqlUguNsGDNCGk.gif` -> 200):
//!   RSC JSON and `og:` tags gave title "See Ya Goodbye GIF by O&O, Inc", uploader "O&O, Inc",
//!   427x240 `giphy.mp4` (100,942 bytes, 206 for `-r 0-1000`), and `giphy.gif` (1,222,967 bytes).
//! - Clips `https://giphy.com/clips/thedrewbarrymoreshow-cake-drew-jiggle-2APBqVLI44TAS42eIh` and
//!   `https://giphy.com/clips/yevbel-travel-good-morning-have-a-great-day-AabbaDqqJL3QRCGT9W`:
//!   RSC JSON carried `video.assets` (`360p`–`1080p` MP4s and `source.mp4`/`source.mov`) and
//!   `duration`; `giphy1080p.mp4` answered 206 (`1,551,979` bytes) for `-r 0-1000` and `giphy.mp4`
//!   answered 200 (`107,505` bytes).

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "giphy";

const HEADERS: &[(&str, &str)] = &[("Accept-Language", "en-US,en;q=0.9")];

pub fn matches(host: &str) -> bool {
    matches!(host, "giphy.com" | "www.giphy.com" | "i.giphy.com" | "media.giphy.com")
        || host
            .strip_prefix("media")
            .and_then(|r| r.strip_suffix(".giphy.com"))
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

fn is_id(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// `(media_id, canonical_or_page_url)` for Giphy GIF, Clip, embed, `media*.giphy.com` or `i.giphy.com` URLs.
pub fn media_ref(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match (host.as_str(), segs.as_slice()) {
        ("giphy.com" | "www.giphy.com", [kind @ ("gifs" | "clips"), slug]) => {
            let id = slug.rsplit('-').next()?;
            is_id(id).then(|| (id.to_string(), format!("https://giphy.com/{kind}/{slug}")))
        }
        ("giphy.com" | "www.giphy.com", ["embed", id, ..]) if is_id(id) => {
            Some(((*id).to_string(), format!("https://giphy.com/gifs/{id}")))
        }
        ("i.giphy.com", [file]) => {
            let id = file.split('.').next()?;
            is_id(id).then(|| (id.to_string(), format!("https://giphy.com/gifs/{id}")))
        }
        (_, ["media", id, _]) if (host == "i.giphy.com" || host.starts_with("media")) && is_id(id) => {
            Some(((*id).to_string(), format!("https://giphy.com/gifs/{id}")))
        }
        (_, ["media", ver, id, _]) if (host == "i.giphy.com" || host.starts_with("media")) && ver.starts_with("v1.") && is_id(id) => {
            Some(((*id).to_string(), format!("https://giphy.com/gifs/{id}")))
        }
        _ => None,
    }
}

fn num(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

/// Locate the `"gif":{...}` object matching `id` inside Next.js `self.__next_f.push([1,"..."])` chunks.
fn extract_gif_json(html: &str, id: &str) -> Option<Value> {
    const MARKER: &str = "self.__next_f.push([1,";
    let mut rest = html;
    while let Some(pos) = rest.find(MARKER) {
        rest = &rest[pos + MARKER.len()..];
        let Some(Ok(chunk)) = serde_json::Deserializer::from_str(rest).into_iter::<String>().next() else {
            continue;
        };
        let mut inner = chunk.as_str();
        while let Some(gp) = inner.find("\"gif\":{") {
            let json_start = &inner[gp + "\"gif\":".len()..];
            if let Some(Ok(v)) = serde_json::Deserializer::from_str(json_start).into_iter::<Value>().next() {
                if v["id"].as_str() == Some(id) {
                    return Some(v);
                }
            }
            inner = &inner[gp + 1..];
        }
    }
    None
}

fn meta_all(html: &str, key: &str) -> Vec<String> {
    let k = regex::escape(key);
    let a = Regex::new(&format!(r#"(?is)<meta[^>]+(?:property|name)\s*=\s*["']{k}["'][^>]*content\s*=\s*["']([^"']*)"#)).unwrap();
    let b = Regex::new(&format!(r#"(?is)<meta[^>]+content\s*=\s*["']([^"']*)["'][^>]*(?:property|name)\s*=\s*["']{k}["']"#)).unwrap();
    a.captures_iter(html)
        .chain(b.captures_iter(html))
        .map(|c| ytdlp_utils::unescape_html(&c[1]))
        .collect()
}

fn meta(html: &str, key: &str) -> Option<String> {
    meta_all(html, key).into_iter().find(|s| !s.is_empty())
}

fn clean_og_title(raw: &str) -> String {
    let mut t = raw.trim();
    for suffix in [" - Find & Share on GIPHY", " - GIPHY Clips", " - GIPHY"] {
        if let Some(stripped) = t.strip_suffix(suffix) {
            t = stripped.trim();
        }
    }
    t.to_string()
}

fn push_unique(formats: &mut Vec<Format>, f: Format) {
    if !f.url.is_empty() && !formats.iter().any(|x| x.url == f.url) {
        formats.push(f);
    }
}

fn formats_from_json(gif: &Value) -> Vec<Format> {
    let mut formats = Vec::new();

    // Clips carry audio-enabled renditions under `video.assets` (360p..1080p, source).
    let mut clip_formats = Vec::new();
    if let Some(assets) = gif["video"]["assets"].as_object() {
        for (key, asset) in assets {
            let Some(src) = asset["url"].as_str().filter(|s| !s.is_empty()) else { continue };
            let ext = ytdlp_utils::determine_ext(src, "mp4");
            let mut f = file_format(&format!("clip-{key}"), src, &ext);
            f.height = num(&asset["height"]).map(|h| h as u32);
            clip_formats.push(f);
        }
    }
    clip_formats.sort_by_key(|f| (f.height.unwrap_or(0), f.ext == "mp4", f.id.clone()));
    let has_clip_video = !clip_formats.is_empty();
    for f in clip_formats {
        push_unique(&mut formats, f);
    }
    if let Some(hls) = gif["video"]["hls_manifest_url"].as_str().filter(|s| !s.is_empty()) {
        push_unique(&mut formats, hls_format(hls));
    }

    // `images` holds silent GIF-loop MP4 renditions (`giphy.mp4`, `giphy-hd.mp4`, `200.mp4`, ...).
    let mut image_mp4s = Vec::new();
    if let Some(images) = gif["images"].as_object() {
        for (key, img) in images {
            if key == "preview" || key.ends_with("_still") {
                continue;
            }
            let src = img["mp4"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or_else(|| img["url"].as_str().filter(|u| ytdlp_utils::determine_ext(u, "") == "mp4"));
            let Some(src) = src else { continue };
            let id = if key == "original" || key == "original_mp4" { "original" } else { key.as_str() };
            let mut f = file_format(id, src, "mp4");
            f.height = num(&img["height"]).map(|h| h as u32);
            f.filesize = num(&img["mp4_size"]).or_else(|| num(&img["size"]));
            f.acodec = None;
            f.preferred = !has_clip_video;
            image_mp4s.push(f);
        }
    }
    // Put `original` (`giphy.mp4`) last among equal-height silent MP4s so format selection prefers it.
    image_mp4s.sort_by_key(|f| (f.height.unwrap_or(0), f.id == "original", f.filesize.unwrap_or(0)));
    for f in image_mp4s {
        push_unique(&mut formats, f);
    }

    let has_mp4 = formats.iter().any(Format::has_video);
    if let Some(gif_url) = gif.pointer("/images/original/url").and_then(Value::as_str).filter(|s| !s.is_empty()) {
        let mut f = file_format("gif", gif_url, "gif");
        f.height = num(&gif["images"]["original"]["height"]).map(|h| h as u32);
        f.filesize = num(&gif["images"]["original"]["size"]);
        f.preferred = !has_mp4;
        push_unique(&mut formats, f);
    }

    formats
}

fn formats_from_og(html: &str) -> Vec<Format> {
    let mut formats = Vec::new();
    if let Some(mp4_url) = meta(html, "og:video:secure_url")
        .or_else(|| meta(html, "og:video"))
        .filter(|u| ytdlp_utils::determine_ext(u, "") == "mp4")
    {
        let mut f = file_format("original", &mp4_url, "mp4");
        f.height = meta(html, "og:video:height").and_then(|h| h.parse().ok());
        f.acodec = None;
        push_unique(&mut formats, f);
    }
    let has_mp4 = !formats.is_empty();
    if let Some(gif_url) = meta_all(html, "og:image")
        .into_iter()
        .find(|u| ytdlp_utils::determine_ext(u, "") == "gif")
    {
        let mut f = file_format("gif", &gif_url, "gif");
        f.height = meta(html, "og:image:height").and_then(|h| h.parse().ok());
        f.preferred = !has_mp4;
        push_unique(&mut formats, f);
    }
    formats
}

/// Last-resort probe of Giphy's deterministic media CDN paths when the HTML page cannot be parsed.
fn probe_media_cdn(http: &Http, id: &str) -> Vec<Format> {
    let mut formats = Vec::new();
    let mp4_url = format!("https://media.giphy.com/media/{id}/giphy.mp4");
    if let Ok(s) = http.open(&mp4_url, &[], Some((0, Some(0)))) {
        if s.status < 400 {
            let mut f = file_format("original", &mp4_url, "mp4");
            f.filesize = s.total.or(s.content_length);
            f.acodec = None;
            formats.push(f);
        }
    }
    let gif_url = format!("https://media.giphy.com/media/{id}/giphy.gif");
    if let Ok(s) = http.open(&gif_url, &[], Some((0, Some(0)))) {
        if s.status < 400 {
            let mut f = file_format("gif", &gif_url, "gif");
            f.filesize = s.total.or(s.content_length);
            f.preferred = formats.is_empty();
            formats.push(f);
        }
    }
    formats
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    static TITLE_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title>(.*?)</title>").unwrap());

    let (id, fetch_url) = media_ref(url)
        .ok_or("Unsupported Giphy link: expected giphy.com/gifs/..., giphy.com/clips/..., media.giphy.com/media/... or i.giphy.com/<id>.gif")?;
    let page = http.get(&fetch_url, HEADERS)?;

    let gif = (page.status < 400)
        .then(|| extract_gif_json(&page.body, &id))
        .flatten();

    let mut formats = match &gif {
        Some(v) => formats_from_json(v),
        None if page.status < 400 => formats_from_og(&page.body),
        None => Vec::new(),
    };
    if formats.is_empty() {
        formats = probe_media_cdn(http, &id);
    }
    if formats.is_empty() {
        return Err(if page.status == 404 {
            "This Giphy item was not found".into()
        } else if page.status >= 400 {
            format!("Giphy says: HTTP {} for this item", page.status)
        } else {
            "This Giphy page has no downloadable media".into()
        });
    }

    let title = gif
        .as_ref()
        .and_then(|v| v["title"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| meta(&page.body, "og:title").map(|t| clean_og_title(&t)).filter(|s| !s.is_empty()))
        .or_else(|| {
            TITLE_TAG
                .captures(&page.body)
                .map(|c| clean_og_title(&ytdlp_utils::unescape_html(&c[1])))
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| format!("Giphy {id}"));

    let uploader = gif
        .as_ref()
        .and_then(|v| {
            v.pointer("/user/display_name")
                .and_then(Value::as_str)
                .or_else(|| v["username"].as_str())
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            meta(&page.body, "twitter:creator")
                .map(|s| s.trim_start_matches('@').to_string())
                .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("giphy"))
        });

    let duration = gif
        .as_ref()
        .and_then(|v| v["video"]["duration"].as_f64())
        .filter(|&d| d > 0.0)
        .map(|d| d.round().max(1.0) as u64);

    let thumbnail = gif
        .as_ref()
        .and_then(|v| {
            v.pointer("/images/original_still/url")
                .or_else(|| v.pointer("/images/480w_still/url"))
                .and_then(Value::as_str)
        })
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| meta(&page.body, "twitter:image"));

    let webpage_url = gif
        .as_ref()
        .and_then(|v| v["url"].as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| meta(&page.body, "og:url"))
        .unwrap_or_else(|| if page.status < 400 { page.final_url } else { fetch_url });

    Ok(Extracted::Media(Media {
        id,
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url,
        thumbnail,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{clean_og_title, extract_gif_json, formats_from_json, formats_from_og, matches, media_ref};

    #[test]
    fn hosts() {
        assert!(matches("giphy.com"));
        assert!(matches("www.giphy.com"));
        assert!(matches("i.giphy.com"));
        assert!(matches("media.giphy.com"));
        assert!(matches("media0.giphy.com"));
        assert!(matches("media4.giphy.com"));
        assert!(!matches("api.giphy.com"));
        assert!(!matches("mediagiphy.com"));
        assert!(!matches("example.com"));
    }

    #[test]
    fn links() {
        assert_eq!(
            media_ref("https://giphy.com/gifs/oskouioskoui-lotr-gifscapade-l49FqlUguNsGDNCGk"),
            Some((
                "l49FqlUguNsGDNCGk".into(),
                "https://giphy.com/gifs/oskouioskoui-lotr-gifscapade-l49FqlUguNsGDNCGk".into(),
            ))
        );
        assert_eq!(
            media_ref("https://www.giphy.com/gifs/l49FqlUguNsGDNCGk/"),
            Some(("l49FqlUguNsGDNCGk".into(), "https://giphy.com/gifs/l49FqlUguNsGDNCGk".into()))
        );
        assert_eq!(
            media_ref("https://giphy.com/clips/thedrewbarrymoreshow-cake-drew-jiggle-2APBqVLI44TAS42eIh?utm=1"),
            Some((
                "2APBqVLI44TAS42eIh".into(),
                "https://giphy.com/clips/thedrewbarrymoreshow-cake-drew-jiggle-2APBqVLI44TAS42eIh".into(),
            ))
        );
        assert_eq!(
            media_ref("https://media.giphy.com/media/l49FqlUguNsGDNCGk/giphy.gif"),
            Some(("l49FqlUguNsGDNCGk".into(), "https://giphy.com/gifs/l49FqlUguNsGDNCGk".into()))
        );
        assert_eq!(
            media_ref("https://media3.giphy.com/media/v1.Y2lkPTc5MGI/2APBqVLI44TAS42eIh/giphy.gif"),
            Some(("2APBqVLI44TAS42eIh".into(), "https://giphy.com/gifs/2APBqVLI44TAS42eIh".into()))
        );
        assert_eq!(
            media_ref("https://i.giphy.com/l49FqlUguNsGDNCGk.gif"),
            Some(("l49FqlUguNsGDNCGk".into(), "https://giphy.com/gifs/l49FqlUguNsGDNCGk".into()))
        );
        assert_eq!(media_ref("https://giphy.com/embed/l49FqlUguNsGDNCGk/twitter/iframe"), Some(("l49FqlUguNsGDNCGk".into(), "https://giphy.com/gifs/l49FqlUguNsGDNCGk".into())));
        assert_eq!(media_ref("https://giphy.com/clips"), None);
        assert_eq!(media_ref("https://giphy.com/explore/reaction"), None);
        assert_eq!(media_ref("https://example.com/gifs/slug-abc123"), None);
    }

    #[test]
    fn rsc_json_and_og_fallbacks() {
        let html = r#"<script>self.__next_f.push([1,"6f:[\"$\",\"$L6\",null,{\"gif\":{\"type\":\"video\",\"id\":\"2APBqVLI44TAS42eIh\",\"url\":\"https://giphy.com/clips/x-2APBqVLI44TAS42eIh\",\"title\":\"Drew Jiggling a Cake\",\"images\":{\"original\":{\"height\":480,\"width\":480,\"size\":\"1981273\",\"url\":\"https://media3.giphy.com/media/2APBqVLI44TAS42eIh/giphy.gif\",\"mp4\":\"https://media3.giphy.com/media/2APBqVLI44TAS42eIh/giphy.mp4\",\"mp4_size\":\"107505\"}},\"video\":{\"duration\":1.1,\"assets\":{\"source\":{\"url\":\"https://media3.giphy.com/media/2APBqVLI44TAS42eIh/source.mov\",\"height\":\"1080\",\"width\":\"1080\"},\"1080p\":{\"url\":\"https://media4.giphy.com/media/2APBqVLI44TAS42eIh/giphy1080p.mp4\",\"height\":\"1080\",\"width\":\"1080\"}}}}}]"])</script>"#;
        let v = extract_gif_json(html, "2APBqVLI44TAS42eIh").unwrap();
        let fs = formats_from_json(&v);
        assert_eq!(fs.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["clip-source", "clip-1080p", "original", "gif"]);
        assert!(fs[1].has_audio());
        assert!(!fs[2].has_audio());
        assert!(!fs[3].preferred);

        let og = r#"
            <meta property="og:title" content="See Ya &amp; Bye - Find &amp; Share on GIPHY"/>
            <meta property="og:image" content="https://media0.giphy.com/media/abc/giphy.webp"/>
            <meta property="og:image" content="https://media0.giphy.com/media/abc/giphy.gif"/>
            <meta property="og:image:height" content="240"/>
            <meta property="og:video:secure_url" content="https://media0.giphy.com/media/abc/giphy.mp4"/>
            <meta property="og:video:height" content="240"/>
        "#;
        assert_eq!(clean_og_title("See Ya & Bye - Find & Share on GIPHY"), "See Ya & Bye");
        let og_fs = formats_from_og(og);
        assert_eq!(og_fs.len(), 2);
        assert_eq!((og_fs[0].ext.as_str(), og_fs[0].height), ("mp4", Some(240)));
        assert_eq!((og_fs[1].ext.as_str(), og_fs[1].preferred), ("gif", false));
    }
}
