//! CNBC video pages (`cnbc.com/video/<yyyy>/<mm>/<dd>/<slug>.html`).
//!
//! The page carries its data as `window.__s_data={...}`; the `clipPlayer` module holds the title,
//! description, duration and `playbackURL`, a plain unencrypted HLS master (up to 1080p). The page's
//! Open Graph `og:video` MP4 is only a 534x300 phone rendition, so this beats generic discovery.
//! Other CNBC pages (articles, shows) go to generic discovery.
//!
//! Independent implementation; yt-dlp's `cnbc.py` (Unlicense) was read for the data layout.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;
use ytdlp_utils::{clean_html, parse_duration};

pub const NAME: &str = "cnbc";

pub fn matches(host: &str) -> bool {
    matches!(host, "cnbc.com" | "www.cnbc.com")
}

/// The video's slug when the link is a CNBC video page.
fn video_slug(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let (first, rest) = segs.split_first()?;
    let (last, dirs) = rest.split_last()?;
    let slug = last.strip_suffix(".html")?;
    (first.eq_ignore_ascii_case("video") && !dirs.is_empty() && !slug.is_empty()).then(|| slug.to_string())
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let Some(slug) = video_slug(url) else {
        // Depth 2: plain media discovery only, so a page whose embed points back here cannot loop.
        return super::generic::extract(http, url, opts, 2);
    };
    let page = http.get(url, &[])?;
    if page.status >= 400 {
        return Err(format!("CNBC returned HTTP {} for this video", page.status));
    }
    from_page(&page.body, &slug, url)
}

/// The `clipPlayer` module's data inside `window.__s_data=`.
fn clip_player(html: &str) -> Option<Value> {
    let rest = &html[html.find("window.__s_data=")? + "window.__s_data=".len()..];
    let data = serde_json::Deserializer::from_str(rest).into_iter::<Value>().next()?.ok()?;
    fn find(v: &Value) -> Option<&Value> {
        match v {
            Value::Object(o) => {
                if o.get("name").and_then(Value::as_str) == Some("clipPlayer") && o.get("data").is_some_and(Value::is_object) {
                    return Some(&o["data"]);
                }
                o.values().find_map(find)
            }
            Value::Array(a) => a.iter().find_map(find),
            _ => None,
        }
    }
    find(&data).cloned()
}

fn from_page(html: &str, slug: &str, url: &str) -> Result<Extracted, String> {
    let c = clip_player(html).ok_or("This CNBC page has no video")?;
    let playback = c["playbackURL"].as_str().ok_or("This CNBC video has no playable stream")?;
    let playback = match playback.strip_prefix("//") {
        Some(rest) => format!("https://{rest}"),
        None => playback.to_string(),
    };
    if !playback.starts_with("https://") {
        return Err("This CNBC video has no playable stream".into());
    }
    let str_of = |k: &str| c[k].as_str().map(str::trim).filter(|s| !s.is_empty());
    let title = str_of("title").or_else(|| str_of("headline")).map(clean_html).unwrap_or_else(|| slug.to_string());
    let duration = match &c["duration"] {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => parse_duration(s.trim()),
        _ => None,
    }
    .filter(|&d| d > 0.0)
    .map(|d| d.round() as u64);
    Ok(Extracted::Media(Media {
        id: str_of("id").unwrap_or(slug).to_string(),
        title,
        uploader: c.pointer("/author/0/name").and_then(Value::as_str).map(str::to_string),
        duration,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: str_of("thumbnail").filter(|u| u.starts_with("https://")).map(str::to_string),
        formats: vec![hls_format(&playback)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;

    const PAGE: &str = r#"<html><script>window.__s_data={"page":{"page":{"layout":[{"columns":[{"modules":[
        {"name":"header","data":{"title":"nope"}},
        {"name":"clipPlayer","data":{"id":"107344774","title":"Here&#x27;s a first look","duration":"65",
         "author":[{"name":"Sean Conlon"}],"thumbnail":"https://image.cnbcfm.com/t.jpg",
         "playbackURL":"//cnbcawsmpvod.akamaized.net/out/v1/a/b/c/master.m3u8"}}]}]}]}}};</script></html>"#;

    #[test]
    fn hosts_and_slugs() {
        assert!(matches("www.cnbc.com") && matches("cnbc.com") && !matches("cnbcfm.com"));
        assert_eq!(video_slug("https://www.cnbc.com/video/2023/12/07/mcdonalds-new-brand.html?x=1").as_deref(), Some("mcdonalds-new-brand"));
        assert_eq!(video_slug("https://www.cnbc.com/2023/12/07/article.html"), None);
        assert_eq!(video_slug("https://www.cnbc.com/video/"), None);
    }

    #[test]
    fn clip_player_module() {
        let Extracted::Media(m) = from_page(PAGE, "slug", "https://www.cnbc.com/video/2023/12/07/slug.html").unwrap() else { panic!() };
        assert_eq!((m.id.as_str(), m.duration, m.uploader.as_deref()), ("107344774", Some(65), Some("Sean Conlon")));
        assert!(m.title.starts_with("Here's"), "{}", m.title);
        assert_eq!(m.formats[0].url, "https://cnbcawsmpvod.akamaized.net/out/v1/a/b/c/master.m3u8");
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
    }

    #[test]
    fn page_without_video() {
        assert!(from_page("<html>window.__s_data={\"page\":{}}</html>", "s", "u").is_err());
        assert!(from_page("<html></html>", "s", "u").is_err());
    }
}
