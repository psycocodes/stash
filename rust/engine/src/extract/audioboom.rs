//! Audioboom podcast episodes (`audioboom.com/posts/<id>[-slug]`, `/posts/<id>.mp3`,
//! `/boos/<id>`, `embeds.audioboom.com/posts/<id>/embed`) and channels
//! (`audioboom.com/channels/<id>[-slug]`, `/channels/<id>.rss`, `/channel/<slug>`,
//! `embeds.audioboom.com/channels/<id>/embed`).
//!
//! Public episode metadata and MP3 URLs (`urls.high_mp3`) come from
//! `api.audioboom.com/audio_clips/<id>`, falling back to the episode webpage's
//! `V5DetailPagePlayer` React props and Open Graph tags when needed (`audioboom.com/posts/<id>.json`
//! answers HTTP 406). Channels are expanded as playlists from their public RSS feed
//! (`audioboom.com/channels/<id>.rss`). Private, locked, or subscriber-only episodes fail with a
//! clear error.
//!
//! Independent implementation; yt-dlp's `audioboom.py` (Unlicense) was read for URL shapes,
//! `V5DetailPagePlayer` props, and metadata fallback tags. Verified live on 2026-12-15:
//! `api.audioboom.com/audio_clips/7398103` and `8128496` returned 200 JSON with `urls.high_mp3`,
//! `title`, `duration`, `channel.title`, and artwork; `audioboom.com/posts/7398103-asim-chaudhry`
//! returned 200 HTML with `V5DetailPagePlayer` props (`posts/7398103.json` answered 406);
//! `audioboom.com/boos/7398103` redirected 301 to `/posts/7398103`; both audio URLs
//! (`dts.podtrac.com/redirect.mp3/audioboom.com/posts/7398103.mp3?...` and
//! `audioboom.com/posts/8128496.mp3`) redirected 302 -> 302 -> 206 `audio/mpeg` on `bytes 0-1000`;
//! `audioboom.com/channels/5003904.rss` and `5003904-lost-dot.rss` returned 200 RSS with 206
//! `<item>` entries; `audioboom.com/channel/perkins` returned 200 HTML linking
//! `https://audioboom.com/channels/5004289.rss`. UNVERIFIED: a live locked or subscriber-only
//! episode payload (none found among public episodes checked).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "audioboom";

const API: &str = "https://api.audioboom.com";
const ACCEPT_JSON: &[(&str, &str)] = &[("Accept", "application/json")];

static PLAYER_PROPS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)data-react-class=["']V5DetailPagePlayer["'][^>]*?data-react-props=["']([^"']+)["']"#)
        .expect("valid regex")
});
static PLAYER_PROPS_REV: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)data-react-props=["']([^"']+)["'][^>]*?data-react-class=["']V5DetailPagePlayer["']"#)
        .expect("valid regex")
});
static CHANNEL_RSS_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"https?://(?:www\.)?audioboom\.com/channels/(\d+)(?:\.rss)?\b"#).expect("valid regex")
});
static POST_ID_IN_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/posts/(\d+)\b").expect("valid regex"));
static CDATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!\[CDATA\[(.*?)\]\]>").expect("valid regex"));
static ITEM_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<item[\s>]").expect("valid regex"));
static RSS_ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<item[\s>](.*?)</item>").expect("valid regex"));
static RSS_TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<title[^>]*>(.*?)</title>").expect("valid regex"));
static RSS_LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<link[^>]*>(.*?)</link>").expect("valid regex"));
static RSS_GUID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<guid[^>]*>(.*?)</guid>").expect("valid regex"));
static RSS_ENCLOSURE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<enclosure[^>]+url=["']([^"']+)["']"#).expect("valid regex"));

pub fn matches(host: &str) -> bool {
    matches!(host, "audioboom.com" | "www.audioboom.com" | "embeds.audioboom.com")
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Episode(String),
    Channel(String),
    ChannelSlug(String),
}

fn leading_digits(seg: &str) -> Option<String> {
    let id = seg.split(['-', '.']).next()?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

fn parse_target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        ["posts" | "boos", seg] | ["posts" | "boos", seg, "embed"] => leading_digits(seg).map(Target::Episode),
        ["channels", seg] | ["channels", seg, "embed" | "episodes"] => leading_digits(seg).map(Target::Channel),
        ["channel", seg] if !seg.is_empty() && host != "embeds.audioboom.com" => {
            Some(Target::ChannelSlug((*seg).to_string()))
        }
        _ => None,
    }
}

fn non_empty_str(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn abs_url(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    url::Url::parse("https://audioboom.com/")
        .and_then(|b| b.join(trimmed))
        .ok()
        .map(|u| u.to_string())
}

fn audio_ext(url: &str) -> String {
    match ytdlp_utils::determine_ext(url, "mp3").to_ascii_lowercase().as_str() {
        e @ ("mp3" | "m4a" | "ogg" | "oga" | "opus" | "flac" | "wav" | "aac" | "weba" | "wma") => e.to_string(),
        _ => "mp3".to_string(),
    }
}

fn duration_secs(v: &Value) -> Option<u64> {
    v.as_u64()
        .or_else(|| v.as_f64().filter(|d| *d >= 0.0).map(|d| d.round() as u64))
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()).filter(|d| *d >= 0.0).map(|d| d.round() as u64))
}

fn api_error_message(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    v.pointer("/errors/0/title")
        .and_then(Value::as_str)
        .or_else(|| v["error"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn looks_locked(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [
        "subscriber-only",
        "subscribers only",
        "subscriber only",
        "members-only",
        "members only",
        "audioboom+",
        "audioboom plus",
        "requires a subscription",
        "premium episode",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn meta(html: &str, key: &str) -> Option<String> {
    let k = regex::escape(key);
    let a = Regex::new(&format!(r#"(?is)<meta[^>]+(?:property|name)\s*=\s*["']{k}["'][^>]*content\s*=\s*["']([^"']+)"#))
        .expect("valid regex");
    let b = Regex::new(&format!(r#"(?is)<meta[^>]+content\s*=\s*["']([^"']+)["'][^>]*(?:property|name)\s*=\s*["']{k}["']"#))
        .expect("valid regex");
    a.captures(html)
        .or_else(|| b.captures(html))
        .map(|c| ytdlp_utils::unescape_html(&c[1]).trim().to_string())
        .filter(|s| !s.is_empty())
}

fn parse_episode_html(html: &str, id: &str) -> Result<Media, String> {
    let props: Value = PLAYER_PROPS
        .captures(html)
        .or_else(|| PLAYER_PROPS_REV.captures(html))
        .and_then(|c| serde_json::from_str(&ytdlp_utils::unescape_html(&c[1])).ok())
        .unwrap_or(Value::Null);
    let clip = &props["clips"][0];

    let audio_url = non_empty_str(&clip["clipURLPriorToLoading"])
        .or_else(|| non_empty_str(&clip["downloadURL"]))
        .or_else(|| meta(html, "og:audio"))
        .and_then(|u| abs_url(&u))
        .ok_or_else(|| {
            if looks_locked(html) {
                "This Audioboom episode is locked or subscriber-only; only public episodes are supported".to_string()
            } else {
                "This Audioboom episode has no public downloadable audio".to_string()
            }
        })?;

    let ext = audio_ext(&audio_url);
    let title = non_empty_str(&clip["title"])
        .or_else(|| meta(html, "og:title"))
        .or_else(|| meta(html, "og:audio:title"))
        .unwrap_or_else(|| format!("Audioboom episode {id}"));
    let uploader = non_empty_str(&clip["author"])
        .or_else(|| meta(html, "og:audio:artist"))
        .or_else(|| meta(html, "twitter:audio:artist_name"));
    let duration = duration_secs(&clip["duration"]);
    let thumbnail = non_empty_str(&clip["image"])
        .or_else(|| meta(html, "og:image"))
        .and_then(|u| abs_url(&u));
    let webpage_url = non_empty_str(&clip["staticLink"])
        .or_else(|| meta(html, "og:url"))
        .unwrap_or_else(|| format!("https://audioboom.com/posts/{id}"));

    Ok(Media {
        id: id.to_string(),
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url,
        thumbnail,
        formats: vec![file_format(&ext, &audio_url, &ext)],
        subtitles: vec![],
        filename: None, live: false,
    })
}

fn check_status(status: u16, kind: &str) -> Result<(), String> {
    match status {
        401 | 403 => Err(format!("This Audioboom {kind} is private or subscriber-only; only public {kind}s are supported")),
        404 => Err(format!("Audioboom says this {kind} does not exist or is private")),
        s if s >= 400 => Err(format!("Audioboom answered HTTP {s} for this {kind}")),
        _ => Ok(()),
    }
}

fn extract_episode_from_page(http: &Http, id: &str) -> Result<Extracted, String> {
    let page = http.get(&format!("https://audioboom.com/posts/{id}"), &[("Accept", "text/html")])?;
    check_status(page.status, "episode")?;
    parse_episode_html(&page.body, id).map(Extracted::Media)
}

fn extract_episode(http: &Http, id: &str) -> Result<Extracted, String> {
    let page = http.get(&format!("{API}/audio_clips/{id}"), ACCEPT_JSON)?;
    if page.status >= 400 {
        if let Some(msg) = (page.status != 401 && page.status != 403 && page.status != 404)
            .then(|| api_error_message(&page.body))
            .flatten()
        {
            return Err(format!("Audioboom error (HTTP {}): {msg}", page.status));
        }
        check_status(page.status, "episode")?;
    }

    let Ok(v) = serde_json::from_str::<Value>(&page.body) else {
        return extract_episode_from_page(http, id);
    };
    if let Some(msg) = v.pointer("/errors/0/title").and_then(Value::as_str).filter(|s| !s.is_empty()) {
        return Err(format!("Audioboom error: {msg}"));
    }

    let clip = &v["body"]["audio_clip"];
    if clip.is_null() {
        return extract_episode_from_page(http, id);
    }

    let Some(audio_url) = clip
        .pointer("/urls/high_mp3")
        .or_else(|| clip.pointer("/urls/mp3"))
        .or_else(|| clip.pointer("/urls/audio"))
        .and_then(non_empty_str)
        .and_then(|u| abs_url(&u))
    else {
        return extract_episode_from_page(http, id).map_err(|e| {
            if clip["processing_state"].as_str().is_some_and(|s| s != "processed") {
                "This Audioboom episode is still processing and has no public audio yet".to_string()
            } else {
                e
            }
        });
    };

    let ext = audio_ext(&audio_url);
    let title = non_empty_str(&clip["title"]).unwrap_or_else(|| format!("Audioboom episode {id}"));
    let uploader = clip
        .pointer("/channel/title")
        .and_then(non_empty_str)
        .or_else(|| clip.pointer("/user/username").and_then(non_empty_str));
    let duration = duration_secs(&clip["duration"]);
    let thumbnail = clip
        .pointer("/urls/post_image/original")
        .or_else(|| clip.pointer("/urls/image"))
        .or_else(|| clip.pointer("/channel/urls/logo_image/original"))
        .or_else(|| clip.pointer("/user/urls/profile_image/original"))
        .and_then(non_empty_str)
        .and_then(|u| abs_url(&u));
    let webpage_url = clip
        .pointer("/urls/detail")
        .and_then(non_empty_str)
        .unwrap_or_else(|| format!("https://audioboom.com/posts/{id}"));

    Ok(Extracted::Media(Media {
        id: id.to_string(),
        title,
        uploader,
        duration,
        extractor: NAME.into(),
        webpage_url,
        thumbnail,
        formats: vec![file_format(&ext, &audio_url, &ext)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn xml_text(s: &str) -> String {
    let unwrapped = CDATA.replace_all(s, "$1");
    ytdlp_utils::clean_html(&unwrapped)
}

fn parse_channel_rss(xml: &str, id: &str) -> Result<Playlist, String> {
    let head = ITEM_START.split(xml).next().unwrap_or(xml);
    let title = RSS_TITLE
        .captures(head)
        .map(|c| xml_text(&c[1]))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("Audioboom channel {id}"));

    let mut entries = Vec::new();
    for cap in RSS_ITEM.captures_iter(xml) {
        let item = &cap[1];
        let ep_title = RSS_TITLE
            .captures(item)
            .map(|c| xml_text(&c[1]))
            .filter(|s| !s.is_empty());
        let link = RSS_LINK
            .captures(item)
            .map(|c| xml_text(&c[1]))
            .and_then(|u| abs_url(&u));
        let enclosure = RSS_ENCLOSURE
            .captures(item)
            .map(|c| ytdlp_utils::unescape_html(&c[1]))
            .and_then(|u| abs_url(&u));
        let guid = RSS_GUID.captures(item).map(|c| xml_text(&c[1])).unwrap_or_default();

        // Prefer an audioboom.com/posts/<id> URL so each entry expands with full metadata.
        let post_url = link
            .as_deref()
            .filter(|u| matches!(parse_target(u), Some(Target::Episode(_))))
            .map(str::to_string)
            .or_else(|| {
                enclosure
                    .as_deref()
                    .and_then(|u| POST_ID_IN_URL.captures(u))
                    .or_else(|| POST_ID_IN_URL.captures(&guid))
                    .map(|c| format!("https://audioboom.com/posts/{}", &c[1]))
            })
            .or(enclosure)
            .or(link);

        let Some(url) = post_url else { continue };
        entries.push(PlaylistEntry { kind: None, url, title: ep_title, thumbnail: None, duration: None });
    }

    if entries.is_empty() {
        return Err("This Audioboom channel has no public episodes".into());
    }

    Ok(Playlist { id: id.to_string(), title, extractor: NAME.into(), entries, thumbnail: None })
}

fn extract_channel(http: &Http, id: &str) -> Result<Extracted, String> {
    let page = http.get(
        &format!("https://audioboom.com/channels/{id}.rss"),
        &[("Accept", "application/rss+xml, application/xml, text/xml")],
    )?;
    check_status(page.status, "channel")?;
    parse_channel_rss(&page.body, id).map(Extracted::Playlist)
}

fn resolve_channel_slug(http: &Http, slug: &str) -> Result<Extracted, String> {
    let page = http.get(&format!("https://audioboom.com/channel/{slug}"), &[("Accept", "text/html")])?;
    check_status(page.status, "channel")?;
    if let Some(Target::Channel(id)) = parse_target(&page.final_url) {
        return extract_channel(http, &id);
    }
    let id = CHANNEL_RSS_LINK
        .captures(&page.body)
        .map(|c| c[1].to_string())
        .ok_or("Could not find a channel RSS feed on this Audioboom channel page")?;
    extract_channel(http, &id)
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match parse_target(url).ok_or(
        "Unsupported Audioboom link: expected an episode (audioboom.com/posts/<id> or /boos/<id>) or a channel (audioboom.com/channels/<id>)",
    )? {
        Target::Episode(id) => extract_episode(http, &id),
        Target::Channel(id) => extract_channel(http, &id),
        Target::ChannelSlug(slug) => resolve_channel_slug(http, &slug),
    }
}

#[cfg(test)]
mod tests {
    use super::{matches, parse_channel_rss, parse_episode_html, parse_target, Target};

    #[test]
    fn hosts() {
        assert!(matches("audioboom.com"));
        assert!(matches("www.audioboom.com"));
        assert!(matches("embeds.audioboom.com"));
        assert!(!matches("audioboom.com.example.org"));
        assert!(!matches("example.com"));
    }

    #[test]
    fn targets() {
        assert_eq!(
            parse_target("https://audioboom.com/posts/7398103-asim-chaudhry"),
            Some(Target::Episode("7398103".into()))
        );
        assert_eq!(
            parse_target("https://www.audioboom.com/posts/8128496.mp3"),
            Some(Target::Episode("8128496".into()))
        );
        assert_eq!(
            parse_target("https://audioboom.com/posts/4279833-3-09-2016-czaban-hour-3?t=0"),
            Some(Target::Episode("4279833".into()))
        );
        assert_eq!(
            parse_target("https://audioboom.com/boos/7398103"),
            Some(Target::Episode("7398103".into()))
        );
        assert_eq!(
            parse_target("https://embeds.audioboom.com/posts/7398103-asim-chaudhry/embed"),
            Some(Target::Episode("7398103".into()))
        );
        assert_eq!(
            parse_target("https://audioboom.com/channels/5003904"),
            Some(Target::Channel("5003904".into()))
        );
        assert_eq!(
            parse_target("https://audioboom.com/channels/5003904-lost-dot-podcast"),
            Some(Target::Channel("5003904".into()))
        );
        assert_eq!(
            parse_target("https://audioboom.com/channels/5003904.rss"),
            Some(Target::Channel("5003904".into()))
        );
        assert_eq!(
            parse_target("https://embeds.audioboom.com/channels/5004289/embed"),
            Some(Target::Channel("5004289".into()))
        );
        assert_eq!(
            parse_target("https://audioboom.com/channel/perkins"),
            Some(Target::ChannelSlug("perkins".into()))
        );
        assert_eq!(parse_target("https://audioboom.com/"), None);
        assert_eq!(parse_target("https://audioboom.com/podcasts"), None);
        assert_eq!(parse_target("https://audioboom.com/posts/abc-slug"), None);
        assert_eq!(parse_target("https://audioboom.com/channels/perkins"), None);
    }

    #[test]
    fn parses_channel_rss() {
        let rss = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel>
<title>Show &amp; Tell</title>
<link>https://example.org/</link>
<item>
  <title><![CDATA[Ep 1 // Intro]]></title>
  <link>https://audioboom.com/posts/8960640</link>
  <enclosure url="https://audioboom.com/posts/8960640.mp3?modified=1&amp;sid=5003904" type="audio/mpeg" />
</item>
<item>
  <title>Ep 2</title>
  <enclosure url="https://pscrb.fm/rss/p/dts.podtrac.com/redirect.mp3/audioboom.com/posts/8960089.mp3?sid=5003904" type="audio/mpeg" />
</item>
</channel></rss>"#;
        let p = parse_channel_rss(rss, "5003904").unwrap();
        assert_eq!(p.id, "5003904");
        assert_eq!(p.title, "Show & Tell");
        assert_eq!(p.entries.len(), 2);
        assert_eq!(p.entries[0].url, "https://audioboom.com/posts/8960640");
        assert_eq!(p.entries[0].title.as_deref(), Some("Ep 1 // Intro"));
        assert_eq!(p.entries[1].url, "https://audioboom.com/posts/8960089");
        assert_eq!(p.entries[1].title.as_deref(), Some("Ep 2"));
    }

    #[test]
    fn parses_player_props_and_og() {
        let html = r#"<html><head>
<meta content="https://audioboom.com/i/35421191" property="og:image">
<meta content="https://audioboom.com/posts/7398103-asim-chaudhry.mp3" property="og:audio">
</head><body>
<div data-react-class="V5DetailPagePlayer" data-react-props="{&quot;clips&quot;:[{&quot;author&quot;:&quot;Sue Perkins&quot;,&quot;clipURLPriorToLoading&quot;:&quot;https://dts.podtrac.com/redirect.mp3/audioboom.com/posts/7398103.mp3?sid=5004289&quot;,&quot;duration&quot;:4000.99,&quot;image&quot;:null,&quot;staticLink&quot;:&quot;https://audioboom.com/posts/7398103&quot;,&quot;title&quot;:&quot;Asim Chaudhry&quot;}]}"></div>
</body></html>"#;
        let m = parse_episode_html(html, "7398103").unwrap();
        assert_eq!(m.title, "Asim Chaudhry");
        assert_eq!(m.uploader.as_deref(), Some("Sue Perkins"));
        assert_eq!(m.duration, Some(4001));
        assert_eq!(m.thumbnail.as_deref(), Some("https://audioboom.com/i/35421191"));
        assert_eq!(
            m.formats[0].url,
            "https://dts.podtrac.com/redirect.mp3/audioboom.com/posts/7398103.mp3?sid=5004289"
        );
        assert_eq!(m.formats[0].ext, "mp3");
    }
}
