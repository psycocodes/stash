//! Generic discovery for links no site extractor claims: direct files, HLS playlists, and pages
//! that declare media in Open Graph / Twitter Card / JSON-LD metadata or `<video>` tags.
//! This does not replace site extractors; pages that build players in JavaScript are reported as
//! unsupported rather than guessed at.

use crate::hls;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol};
use regex::Regex;
use std::io::Read;
use std::sync::LazyLock;

pub const NAME: &str = "generic";
pub(crate) const RADIO_FORMAT: &str = "direct-radio";

const HTML_LIMIT: u64 = 8 * 1024 * 1024;

fn ext_from_mime(ct: &str) -> Option<&'static str> {
    let ct = ct.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    Some(match ct.as_str() {
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "video/x-matroska" => "mkv",
        "video/quicktime" => "mov",
        "video/mp2t" => "ts",
        "audio/mpeg" => "mp3",
        "audio/aac" | "audio/aacp" | "audio/x-aac" => "aac",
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

fn ext_from_path(url: &str) -> Option<String> {
    let path = url::Url::parse(url).ok()?.path().to_string();
    let name = path.rsplit('/').next()?;
    let (_, ext) = name.rsplit_once('.')?;
    (ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric())).then(|| ext.to_ascii_lowercase())
}

fn filename_from(url: &str, disposition: Option<&str>) -> Option<String> {
    if let Some(d) = disposition {
        let re = Regex::new(r#"(?i)filename\*=UTF-8''([^;]+)|filename="?([^";]+)"?"#).unwrap();
        if let Some(c) = re.captures(d) {
            let raw = c.get(1).or(c.get(2)).unwrap().as_str();
            let decoded = url::form_urlencoded::parse(format!("x={raw}").as_bytes()).next().map(|(_, v)| v.to_string());
            return decoded.filter(|s| !s.is_empty());
        }
    }
    let u = url::Url::parse(url).ok()?;
    let last = u.path_segments()?.next_back()?.to_string();
    let decoded = url::form_urlencoded::parse(format!("x={last}").as_bytes()).next().map(|(_, v)| v.to_string())?;
    (!decoded.is_empty()).then_some(decoded)
}

fn media_kind(ext: &str) -> (Option<String>, Option<String>) {
    match ext {
        "mp4" | "webm" | "mkv" | "mov" | "ts" | "m4v" | "3gp" | "m3u8" => (Some("unknown".into()), Some("unknown".into())),
        "mp3" | "m4a" | "ogg" | "opus" | "weba" | "flac" | "wav" | "aac" => (None, Some("unknown".into())),
        _ => (None, None),
    }
}

fn format(id: &str, url: &str, ext: &str, protocol: Protocol) -> Format {
    let (vcodec, acodec) = media_kind(ext);
    Format {
        id: id.into(),
        url: url.into(),
        protocol,
        ext: ext.into(),
        vcodec,
        acodec,
        height: None,
        fps: None,
        bitrate: None,
        filesize: None,
        language: None,
        preferred: true,
        animated_gif: false,
        headers: vec![],
    }
}

fn meta(html: &str, key: &str) -> Option<String> {
    let k = regex::escape(key);
    let a = Regex::new(&format!(r#"(?is)<meta[^>]+(?:property|name)\s*=\s*["']{k}["'][^>]*content\s*=\s*["']([^"']+)"#)).unwrap();
    let b = Regex::new(&format!(r#"(?is)<meta[^>]+content\s*=\s*["']([^"']+)["'][^>]*(?:property|name)\s*=\s*["']{k}["']"#)).unwrap();
    a.captures(html).or_else(|| b.captures(html)).map(|c| ytdlp_utils::unescape_html(&c[1]))
}

/// `VideoObject` / `AudioObject` entries of the page's JSON-LD blocks, `@graph`s included.
fn json_ld(html: &str) -> Vec<serde_json::Value> {
    fn walk(v: serde_json::Value, out: &mut Vec<serde_json::Value>) {
        match v {
            serde_json::Value::Array(items) => items.into_iter().for_each(|i| walk(i, out)),
            serde_json::Value::Object(mut o) => {
                if let Some(g) = o.remove("@graph") {
                    walk(g, out);
                }
                let ty = o.get("@type").map(|t| t.to_string()).unwrap_or_default();
                if ty.contains("VideoObject") || ty.contains("AudioObject") {
                    out.push(serde_json::Value::Object(o));
                } else if let Some(v) = o.remove("video").or_else(|| o.remove("audio")) {
                    walk(v, out);
                }
            }
            _ => {}
        }
    }
    let re = Regex::new(r#"(?is)<script[^>]+type\s*=\s*["']application/ld\+json["'][^>]*>(.*?)</script>"#).unwrap();
    let mut out = Vec::new();
    for c in re.captures_iter(html) {
        if let Ok(v) = serde_json::from_str(c[1].trim()) {
            walk(v, &mut out);
        }
    }
    out
}

/// Media URLs declared by the page, in priority order.
pub fn discover(html: &str, base: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |u: String| {
        let u = hls::resolve(base, &ytdlp_utils::unescape_html(&u));
        if u.starts_with("http") && !out.contains(&u) {
            out.push(u);
        }
    };
    for k in ["og:video:secure_url", "og:video:url", "og:video", "twitter:player:stream", "og:audio:secure_url", "og:audio"] {
        if let Some(v) = meta(html, k) {
            push(v);
        }
    }
    for o in json_ld(html) {
        for k in ["contentUrl", "embedUrl"] {
            if let Some(u) = o.get(k).and_then(|v| v.as_str()) {
                push(u.to_string());
            }
        }
    }
    for re in [
        r#""contentUrl"\s*:\s*"([^"]+)""#,
        r#"(?is)<(?:video|audio|source)[^>]+src\s*=\s*["']([^"']+)["']"#,
        r#"["'](https?:[^"'\s]+\.(?:m3u8|mp4|webm|mp3|m4a)(?:\?[^"'\s]*)?)["']"#,
    ] {
        for c in Regex::new(re).unwrap().captures_iter(html) {
            push(c[1].replace("\\/", "/"));
        }
    }
    out
}

pub fn extract(http: &Http, url: &str, opts: &Options, depth: u8) -> Result<Extracted, String> {
    let mut s = http.open(url, &[], None)?;
    if s.status >= 400 {
        return Err(format!("The server answered HTTP {} for this link", s.status));
    }
    let ct = s.content_type.to_ascii_lowercase();
    let final_url = s.final_url.clone();
    let path_ext = ext_from_path(&final_url);
    if ct.contains("mpegurl") || path_ext.as_deref() == Some("m3u8") {
        let mut f = format("hls", &final_url, "mp4", Protocol::Hls);
        f.ext = "mp4".into();
        return Ok(Extracted::Media(simple_media(url, &final_url, None, vec![f], None)));
    }
    if ct.contains("dash+xml") || path_ext.as_deref() == Some("mpd") {
        let mut buf = Vec::new();
        s.reader.by_ref().take(HTML_LIMIT).read_to_end(&mut buf).map_err(|e| e.to_string())?;
        let mpd = String::from_utf8_lossy(&buf);
        let mut media = simple_media(url, &final_url, None, crate::dash::formats(&mpd, &final_url)?, None);
        media.subtitles = crate::dash::subtitles(&mpd, &final_url);
        return Ok(Extracted::Media(media));
    }
    let xml = ct.contains("xml") || ct.contains("rss") || matches!(path_ext.as_deref(), Some("rss" | "xml" | "xspf" | "atom"));
    if xml && !ct.contains("xhtml") {
        let mut buf = Vec::new();
        s.reader.by_ref().take(HTML_LIMIT).read_to_end(&mut buf).map_err(|e| e.to_string())?;
        if let Some((title, entries)) = feed(&String::from_utf8_lossy(&buf), &final_url) {
            let id = format!("{:x}", fnv(&final_url));
            let title = title.unwrap_or_else(|| format!("{} {id}", crate::http::host_of(&final_url)));
            return Ok(Extracted::Playlist(Playlist { id, title, extractor: NAME.into(), entries, thumbnail: None }));
        }
    }
    if !(ct.contains("text/html") || ct.contains("xhtml")) {
        // A direct file: keep the server's bytes and name as they are.
        let name = filename_from(&final_url, s.content_disposition.as_deref());
        let ext = name
            .as_deref()
            .and_then(|n| n.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()))
            .or(path_ext)
            .or(ext_from_mime(&ct).map(str::to_string))
            .unwrap_or_else(|| "bin".into());
        let mut f = format("direct", &final_url, &ext, Protocol::Https);
        let live = s.live && f.has_audio() && !f.has_video();
        if live {
            f.id = RADIO_FORMAT.into();
        }
        f.filesize = s.content_length;
        let m = Media { live, ..simple_media(url, &final_url, name.clone(), vec![f], name) };
        return Ok(Extracted::Media(m));
    }
    let mut buf = Vec::new();
    s.reader.by_ref().take(HTML_LIMIT).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let html = String::from_utf8_lossy(&buf).into_owned();
    let title = meta(&html, "og:title")
        .or_else(|| json_ld(&html).iter().find_map(|o| o.get("name")?.as_str().map(ytdlp_utils::clean_html)))
        .or_else(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap().captures(&html).map(|c| ytdlp_utils::clean_html(&c[1])))
        .filter(|t| !t.is_empty());
    // A hosted player embedded in the page (Wistia, JW Player, Vidyard, Brightcove, Kaltura, a Mastodon post).
    if depth < 2 {
        let embed = [super::wistia::find_embeds, super::jwplayer::find_embeds, super::vidyard::find_embeds, super::brightcove::find_embeds, super::kaltura::find_embeds, super::mastodon::find_embeds, super::cloudflarestream::find_embeds, super::videopress::find_embeds, super::bunnycdn::find_embeds, super::mux::find_embeds]
            .iter()
            .find_map(|find| find(&html).into_iter().next());
        if let Some(e) = embed {
            return super::extract_depth(http, &e, opts, depth + 1);
        }
    }
    for cand in discover(&html, &final_url) {
        // An embed of a site we support natively (a YouTube iframe, for example).
        if depth < 2 {
            if let Some(site) = super::site_for(&cand) {
                if site != NAME {
                    return super::extract_depth(http, &cand, opts, depth + 1);
                }
            }
        }
        // No file extension (often an HTML player page in og:video): trust only a media content type.
        let ext = match ext_from_path(&cand) {
            Some(e) => e,
            None => match probe_type(http, &cand) {
                Some(e) => e,
                None => continue,
            },
        };
        let (proto, ext) = if ext == "m3u8" { (Protocol::Hls, "mp4".to_string()) } else { (Protocol::Https, ext) };
        if media_kind(&ext) == (None, None) {
            continue;
        }
        let f = format(if proto == Protocol::Hls { "hls" } else { "direct" }, &cand, &ext, proto);
        let thumb = meta(&html, "og:image");
        let mut m = simple_media(url, &final_url, title, vec![f], None);
        m.thumbnail = thumb;
        return Ok(Extracted::Media(m));
    }
    Err(format!(
        "Unsupported link: no site extractor for {} and the page declares no downloadable media",
        crate::http::host_of(&final_url)
    ))
}

/// Text of an XML element body: CDATA unwrapped, tags stripped, entities decoded.
fn xml_text(s: &str) -> String {
    static CDATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!\[CDATA\[(.*?)\]\]>").unwrap());
    let s = CDATA.replace_all(s, "$1");
    ytdlp_utils::clean_html(&s)
}

/// Entries of an RSS/podcast, Atom or XSPF document: enclosure (else link) per item, or track location.
fn feed(xml: &str, base: &str) -> Option<(Option<String>, Vec<PlaylistEntry>)> {
    let title_re = Regex::new(r"(?s)<title[^>]*>(.*?)</title>").unwrap();
    let title = |s: &str| title_re.captures(s).map(|c| xml_text(&c[1])).filter(|t| !t.is_empty());
    let abs = |u: String| url::Url::parse(base).and_then(|b| b.join(ytdlp_utils::unescape_html(u.trim()).as_str())).ok().map(|u| u.to_string());
    let (item_re, url_res): (&str, &[&str]) = if Regex::new(r"<rss[\s>]").unwrap().is_match(xml) {
        // Podcast feeds may list artwork before the audio rendition.
        (r"(?s)<item[\s>](.*?)</item>", &[
            r#"<enclosure[^>]+url=["']([^"']+)"#,
            r#"<media:content[^>]+(?:type=["'](?:audio|video)/|medium=["'](?:audio|video)["'])[^>]+url=["']([^"']+)"#,
            r#"<media:content[^>]+url=["']([^"']+)["'][^>]+(?:type=["'](?:audio|video)/|medium=["'](?:audio|video)["'])"#,
            r#"<media:content[^>]+url=["']([^"']+)"#,
            r"(?s)<link>(.*?)</link>",
        ])
    } else if Regex::new(r"<feed[\s>]").unwrap().is_match(xml) {
        (r"(?s)<entry[\s>](.*?)</entry>", &[r#"<link[^>]+rel=["']enclosure["'][^>]+href=["']([^"']+)"#, r#"<link[^>]+href=["']([^"']+)"#])
    } else if Regex::new(r"<playlist[^>]+xspf").unwrap().is_match(xml) {
        (r"(?s)<track[\s>](.*?)</track>", &[r"(?s)<location>(.*?)</location>"])
    } else {
        return None;
    };
    let urls: Vec<_> = url_res.iter().map(|re| Regex::new(re).unwrap()).collect();
    let entries: Vec<PlaylistEntry> = Regex::new(item_re)
        .unwrap()
        .captures_iter(xml)
        .filter_map(|c| {
            let item = &c[1];
            let url = urls.iter().find_map(|re| re.captures(item).map(|c| xml_text(&c[1])).and_then(abs))?;
            Some(PlaylistEntry { kind: None, url, title: title(item), thumbnail: None, duration: None })
        })
        .collect();
    // The feed's own title is the first <title> outside any item.
    let head = Regex::new(r"(?s)<(?:item|entry|track)[\s>]").unwrap().split(xml).next().unwrap_or("");
    (!entries.is_empty()).then(|| (title(head), entries))
}

/// Extension for a URL whose server says it is audio, video or HLS; `None` for pages and errors.
fn probe_type(http: &Http, url: &str) -> Option<String> {
    let s = http.open(url, &[], Some((0, Some(0)))).ok()?;
    let ct = s.content_type.to_ascii_lowercase();
    if s.status >= 400 {
        None
    } else if ct.contains("mpegurl") {
        Some("m3u8".into())
    } else if ct.starts_with("video/") || ct.starts_with("audio/") {
        ext_from_mime(&ct).map(str::to_string)
    } else {
        None
    }
}

fn simple_media(url: &str, final_url: &str, title: Option<String>, formats: Vec<Format>, filename: Option<String>) -> Media {
    let host = crate::http::host_of(final_url);
    let id = format!("{:x}", fnv(final_url));
    Media {
        title: title.unwrap_or_else(|| format!("{host} {id}")),
        id,
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: None,
        formats,
        subtitles: vec![],
        filename,
        live: false,
    }
}

/// Stable short hash for IDs of generic media.
pub fn fnv(s: &str) -> u32 {
    s.bytes().fold(0x811c9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x01000193))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_meta_and_tags() {
        let html = r#"<meta property="og:video" content="https://cdn.example/v.mp4?a=1&amp;b=2"><video src="/media/clip.webm"></video>"#;
        assert_eq!(discover(html, "https://site.example/page"), vec!["https://cdn.example/v.mp4?a=1&b=2", "https://site.example/media/clip.webm"]);
    }

    #[test]
    fn discovers_json_ld() {
        let html = r#"<script type="application/ld+json">{"@context":"https://schema.org","@graph":[{"@type":"WebPage"},
            {"@type":"VideoObject","name":"Talk","contentUrl":"https:\/\/cdn.example\/t.mp4","embedUrl":"https://www.youtube.com/embed/abc"}]}</script>"#;
        assert_eq!(discover(html, "https://site.example/"), vec!["https://cdn.example/t.mp4", "https://www.youtube.com/embed/abc"]);
    }

    #[test]
    fn podcast_artwork_does_not_hide_audio() {
        for audio in [r#"url="ep.mp3" type="audio/mpeg""#, r#"medium="audio" url="ep.mp3""#] {
            let rss = format!(r#"<rss><item><media:content url="thumb.jpg" medium="image"/><media:content {audio}/></item></rss>"#);
            assert_eq!(feed(&rss, "https://s/feed.xml").unwrap().1[0].url, "https://s/ep.mp3");
        }
    }

    #[test]
    fn feeds() {
        let rss = r#"<rss><channel><title>Show &amp; Tell</title><item><title><![CDATA[Ep 1]]></title><link>https://s/1</link>
            <enclosure url="/a/1.mp3" type="audio/mpeg"/></item><item><title>Ep 2</title><link>https://s/2</link></item></channel></rss>"#;
        let (t, e) = feed(rss, "https://s/feed.xml").unwrap();
        assert_eq!(t.as_deref(), Some("Show & Tell"));
        assert_eq!(e.iter().map(|e| (e.url.as_str(), e.title.as_deref())).collect::<Vec<_>>(), vec![("https://s/a/1.mp3", Some("Ep 1")), ("https://s/2", Some("Ep 2"))]);
        let xspf = r#"<playlist version="1" xmlns="http://xspf.org/ns/0/"><trackList><track><location>x.ogg</location></track></trackList></playlist>"#;
        assert_eq!(feed(xspf, "https://s/p.xspf").unwrap().1[0].url, "https://s/x.ogg");
        assert!(feed("<svg></svg>", "https://s/").is_none());
    }

    #[test]
    fn filenames() {
        assert_eq!(filename_from("https://h/x.pdf", Some("attachment; filename=\"Report 1.pdf\"")).as_deref(), Some("Report 1.pdf"));
        assert_eq!(filename_from("https://h/dir/My%20File.txt?x=1", None).as_deref(), Some("My File.txt"));
    }
}
