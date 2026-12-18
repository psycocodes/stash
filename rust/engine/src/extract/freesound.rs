//! Freesound sounds (`freesound.org/people/<user>/sounds/<id>/`): the site's public MP3 *preview*
//! renditions (high quality, about 128 kb/s, and low quality, about 64 kb/s) named by the page's
//! `og:audio` tag. They are complete sounds, re-encoded; the original upload (often WAV or FLAC)
//! needs a Freesound login and is not downloaded.
//!
//! Independent implementation; yt-dlp's `freesound.py` (Unlicense) was read for the og tags and the
//! `-lq.mp3` to `-hq.mp3` preview naming.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use std::sync::LazyLock;
use ytdlp_utils::unescape_html;

pub const NAME: &str = "freesound";

static SOUND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/people/[^/]+/sounds/(\d+)/?$").unwrap());
static META_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<meta\b[^>]*>").unwrap());
static META_PROP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)\bproperty\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());
static META_CONTENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)\bcontent\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "freesound.org" | "www.freesound.org")
}

fn sound_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    SOUND.captures(u.path()).map(|c| c[1].to_string())
}

fn attr<'a>(re: &Regex, tag: &'a str) -> Option<&'a str> {
    let c = re.captures(tag)?;
    c.get(1).or_else(|| c.get(2)).map(|m| m.as_str())
}

/// The `content` of `<meta property="<prop>" content="...">` (either attribute order).
fn meta(html: &str, prop: &str) -> Option<String> {
    for m in META_TAG.find_iter(html) {
        let tag = m.as_str();
        if attr(&META_PROP, tag).is_some_and(|p| p.eq_ignore_ascii_case(prop))
            && let Some(raw) = attr(&META_CONTENT, tag)
        {
            let v = unescape_html(raw).trim().to_string();
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    None
}

fn parse(html: &str, id: &str, page: &str) -> Result<Media, String> {
    let audio = meta(html, "og:audio").ok_or("Freesound page has no audio preview")?;
    // The page prints the CDN link after the site origin ("https://freesound.orghttps://cdn...").
    let audio = audio.rfind("https://").map_or(audio.as_str(), |i| &audio[i..]).to_string();
    let mut formats = Vec::new();
    // The `-hq` rendition sits next to the `-lq` one the page names; nominal bitrates only rank them.
    if let Some(base) = audio.strip_suffix("-lq.mp3") {
        let mut hq = file_format("preview-hq", &format!("{base}-hq.mp3"), "mp3");
        hq.bitrate = Some(128_000);
        formats.push(hq);
    }
    let mut lq = file_format("preview-lq", &audio, "mp3");
    lq.bitrate = Some(64_000);
    formats.push(lq);
    Ok(Media {
        id: id.to_string(),
        title: meta(html, "og:audio:title").or_else(|| meta(html, "og:title")).unwrap_or_else(|| format!("Freesound {id}")),
        uploader: meta(html, "og:audio:artist"),
        duration: None,
        extractor: NAME.into(),
        webpage_url: page.to_string(),
        thumbnail: meta(html, "og:image"),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = sound_id(url).ok_or("Unsupported Freesound link: expected freesound.org/people/<user>/sounds/<id>/")?;
    let page = http.get(url, &[])?;
    match page.status {
        404 => return Err("Freesound says this sound does not exist or was removed".into()),
        s if s >= 400 => return Err(format!("Freesound answered HTTP {s}")),
        _ => {}
    }
    Ok(Extracted::Media(parse(&page.body, &id, url)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<html><head>
<meta property="og:title" content="gulls &amp; city.wav by miklovan" />
<meta property="og:audio" content="https://freesound.orghttps://cdn.freesound.org/previews/194/194503_224081-lq.mp3" />
<meta property="og:audio:artist" content="miklovan" />
<meta property="og:audio:title" content="gulls in the city.wav" />
<meta content="https://cdn.freesound.org/displays/194/194503_224081_wave_M.png" property="og:image" />
</head></html>"#;

    #[test]
    fn links() {
        assert_eq!(sound_id("http://www.freesound.org/people/miklovan/sounds/194503/").as_deref(), Some("194503"));
        assert_eq!(sound_id("https://freesound.org/people/miklovan/sounds/194503").as_deref(), Some("194503"));
        assert_eq!(sound_id("https://freesound.org/people/miklovan/"), None);
        assert!(matches("freesound.org"));
    }

    #[test]
    fn preview_formats() {
        let m = parse(PAGE, "194503", "https://freesound.org/people/miklovan/sounds/194503/").unwrap();
        assert_eq!((m.title.as_str(), m.uploader.as_deref()), ("gulls in the city.wav", Some("miklovan")));
        let urls: Vec<_> = m.formats.iter().map(|f| f.url.as_str()).collect();
        assert_eq!(urls, ["https://cdn.freesound.org/previews/194/194503_224081-hq.mp3", "https://cdn.freesound.org/previews/194/194503_224081-lq.mp3"]);
        assert_eq!(m.thumbnail.as_deref(), Some("https://cdn.freesound.org/displays/194/194503_224081_wave_M.png"));
        assert!(parse("<html></html>", "1", "x").is_err());
    }
}
