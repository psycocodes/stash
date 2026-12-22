//! Audiomack songs, albums and playlists (`audiomack.com/<artist>/song/<slug>`, `/album/<slug>`,
//! `/playlist/<slug>`, plus legacy `/song/<artist>/<slug>` and `/embed/...` URLs) through the
//! public `api.audiomack.com/v1` endpoints using the web player's OAuth 1.0a client key.
//!
//! Full HQ tracks (M4A/MP3) are returned via `/v1/music/play/<id>` without a user login. Private
//! and Audiomack+-only tracks fail with that reason.
//!
//! Independent implementation written against the live v1 API and web player flow on 2026-12-16.

use super::file_format;
use crate::http::Http;
use crate::model::{first_thumbnail, Extracted, Media, Options, Playlist, PlaylistEntry};
use aws_lc_rs::hmac;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use ytdlp_utils::determine_ext;

pub const NAME: &str = "audiomack";

const API: &str = "https://api.audiomack.com/v1";
/// Public web player OAuth 1.0a client key/secret published in audiomack.com's JS; not a user credential.
const CONSUMER_KEY: &str = "audiomack-web";
const CONSUMER_SECRET: &str = "bd8a07e9f23fbe9d808646b730f89b8e";

static SLUG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9._-]+$").unwrap());
static NONCE_SEQ: AtomicU64 = AtomicU64::new(1);

pub fn matches(host: &str) -> bool {
    matches!(host, "audiomack.com" | "www.audiomack.com")
}

#[derive(Debug, PartialEq)]
enum Kind {
    Song(String, String),
    Album(String, String),
    Playlist(String, String),
}

fn target(url: &str) -> Result<Kind, String> {
    let bad = || {
        "Unsupported Audiomack link: expected audiomack.com/<artist>/song/<slug>, /album/<slug> or /playlist/<slug>".to_string()
    };
    let u = url::Url::parse(url).map_err(|_| bad())?;
    let segs: Vec<&str> = u.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect()).unwrap_or_default();
    let segs = if segs.first() == Some(&"embed") { &segs[1..] } else { segs.as_slice() };
    let (kind, artist, slug) = match segs {
        [a, k @ ("song" | "album" | "playlist"), s] => (*k, *a, *s),
        [k @ ("song" | "album" | "playlist"), a, s] => (*k, *a, *s),
        _ => return Err(bad()),
    };
    if !SLUG.is_match(artist) || !SLUG.is_match(slug) {
        return Err(bad());
    }
    Ok(match kind {
        "song" => Kind::Song(artist.to_string(), slug.to_string()),
        "album" => Kind::Album(artist.to_string(), slug.to_string()),
        _ => Kind::Playlist(artist.to_string(), slug.to_string()),
    })
}

/// RFC 5849 percent-encoding: unreserved `[A-Za-z0-9._~-]` kept, all other bytes `%XX` uppercase.
fn pct(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
        let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn oauth_header(base_url: &str, params: &[(&str, &str)], timestamp: u64, nonce: &str) -> String {
    let mut oauth = vec![
        ("oauth_consumer_key", CONSUMER_KEY),
        ("oauth_nonce", nonce),
        ("oauth_signature_method", "HMAC-SHA1"),
        ("oauth_timestamp", ""),
        ("oauth_version", "1.0"),
    ];
    let ts = timestamp.to_string();
    oauth[3].1 = &ts;

    let mut all: Vec<(String, String)> = oauth.iter().chain(params.iter()).map(|(k, v)| (pct(k), pct(v))).collect();
    all.sort();
    let qs = all.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&");
    let base_string = format!("GET&{}&{}", pct(base_url), pct(&qs));

    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, format!("{CONSUMER_SECRET}&").as_bytes());
    let sig = base64_encode(hmac::sign(&key, base_string.as_bytes()).as_ref());

    let mut header_params: Vec<(&str, &str)> = oauth;
    header_params.push(("oauth_signature", &sig));
    header_params.sort_by_key(|(k, _)| *k);
    let joined = header_params.into_iter().map(|(k, v)| format!(r#"{k}="{}""#, pct(v))).collect::<Vec<_>>().join(", ");
    format!("OAuth {joined}")
}

fn api(http: &Http, path: &str, params: &[(&str, &str)]) -> Result<Value, String> {
    let base_url = format!("{API}/{path}");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let ts = now.as_secs();
    let nonce = format!("{:x}{:x}", now.as_nanos(), NONCE_SEQ.fetch_add(1, Ordering::Relaxed));
    let auth = oauth_header(&base_url, params, ts, &nonce);

    let full_url = if params.is_empty() {
        base_url
    } else {
        let q = params.iter().map(|(k, v)| format!("{}={}", pct(k), pct(v))).collect::<Vec<_>>().join("&");
        format!("{base_url}?{q}")
    };
    let page = http.get(&full_url, &[("Authorization", &auth), ("Accept", "application/json")])?;
    match page.status {
        404 => Err("Audiomack says this track, album or playlist does not exist".into()),
        401 | 403 => Err("Audiomack refused this item (it may be private or restricted)".into()),
        s if s >= 400 => Err(format!("Audiomack answered HTTP {s}")),
        _ => serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from Audiomack: {e}")),
    }
}

fn s(v: &Value) -> Option<String> {
    v.as_str().filter(|x| !x.is_empty()).map(str::to_string)
}

fn id_str(v: &Value) -> Option<String> {
    v.as_u64().map(|n| n.to_string()).or_else(|| s(v))
}

fn is_yes(v: &Value) -> bool {
    v.as_bool() == Some(true) || v.as_str() == Some("yes")
}

fn song_media(r: &Value, signed_url: &str, page: &str) -> Result<Media, String> {
    if is_yes(&r["private"]) {
        return Err("This Audiomack track is private".into());
    }
    if is_yes(&r["premium_user_only"]) {
        return Err("This Audiomack track requires Audiomack+ (supporters only)".into());
    }
    if !signed_url.starts_with("http") {
        return Err("Audiomack returned no playable stream URL".into());
    }
    let id = id_str(&r["id"]).ok_or("Audiomack track has no id")?;
    let ext = determine_ext(signed_url, "mp3");
    let duration = r["duration"].as_u64().or_else(|| r["duration"].as_str().and_then(|d| d.parse().ok()));
    Ok(Media {
        id,
        title: s(&r["title"]).unwrap_or_else(|| "Audiomack track".into()),
        uploader: s(&r["artist"]).or_else(|| s(&r["uploader"]["name"])),
        duration,
        extractor: NAME.into(),
        webpage_url: page.to_string(),
        thumbnail: s(&r["image"]).or_else(|| s(&r["image_base"])),
        formats: vec![file_format(&ext, signed_url, &ext)],
        subtitles: vec![],
        filename: None,
        live: false,
    })
}

fn collection(r: &Value, default_artist: &str, fallback_title: &str) -> Result<Playlist, String> {
    let id = id_str(&r["id"]).ok_or("Audiomack collection has no id")?;
    let tracks = r["tracks"].as_array().ok_or("Audiomack collection has no tracks")?;
    let parent_uploader = s(&r["uploader"]["url_slug"]);
    let entries = tracks
        .iter()
        .filter_map(|t| {
            let slug = s(&t["url_slug"])?;
            let uploader = s(&t["uploader_url_slug"])
                .or_else(|| s(&t["uploader"]["url_slug"]))
                .or_else(|| parent_uploader.clone())
                .unwrap_or_else(|| default_artist.to_string());
            Some(PlaylistEntry {
                url: format!("https://audiomack.com/{uploader}/song/{slug}"),
                title: s(&t["title"]),
                thumbnail: s(&t["image"]).or_else(|| s(&t["image_base"])),
                duration: t["duration"].as_u64().or_else(|| t["duration"].as_str().and_then(|d| d.parse().ok())),
                kind: Some("audio".into()),
            })
        })
        .collect::<Vec<_>>();
    let thumbnail = s(&r["image"]).or_else(|| s(&r["image_base"])).or_else(|| first_thumbnail(&entries));
    Ok(Playlist { id, title: s(&r["title"]).unwrap_or_else(|| fallback_title.into()), extractor: NAME.into(), entries, thumbnail })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match target(url)? {
        Kind::Song(artist, slug) => {
            let meta = api(http, &format!("music/song/{artist}/{slug}"), &[])?;
            let r = &meta["results"];
            if r.is_null() {
                return Err("Audiomack returned no track metadata".into());
            }
            if is_yes(&r["private"]) {
                return Err("This Audiomack track is private".into());
            }
            if is_yes(&r["premium_user_only"]) {
                return Err("This Audiomack track requires Audiomack+ (supporters only)".into());
            }
            let id = id_str(&r["id"]).ok_or("Audiomack track has no id")?;
            let play = api(http, &format!("music/play/{id}"), &[("environment", "desktop-web"), ("hq", "true"), ("section", "/song")])?;
            let signed = s(&play["signedUrl"]).or_else(|| s(&play["url"])).ok_or_else(|| {
                s(&play["message"]).unwrap_or_else(|| "Audiomack returned no stream URL for this track".into())
            })?;
            Ok(Extracted::Media(song_media(r, &signed, url)?))
        }
        Kind::Album(artist, slug) => {
            let meta = api(http, &format!("music/album/{artist}/{slug}"), &[])?;
            Ok(Extracted::Playlist(collection(&meta["results"], &artist, "Audiomack album")?))
        }
        Kind::Playlist(artist, slug) => {
            let meta = api(http, &format!("playlist/{artist}/{slug}"), &[])?;
            Ok(Extracted::Playlist(collection(&meta["results"], &artist, "Audiomack playlist")?))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn links() {
        assert!(matches("audiomack.com") && matches("www.audiomack.com") && !matches("creators.audiomack.com"));
        assert_eq!(target("https://audiomack.com/khan-bhaini/song/december-2").unwrap(), Kind::Song("khan-bhaini".into(), "december-2".into()));
        assert_eq!(target("http://www.audiomack.com/song/roosh-williams/extraordinary").unwrap(), Kind::Song("roosh-williams".into(), "extraordinary".into()));
        assert_eq!(target("https://audiomack.com/embed/song/41/mvp-4473308").unwrap(), Kind::Song("41".into(), "mvp-4473308".into()));
        assert_eq!(target("https://audiomack.com/noodah005/album/champion-story-3464008").unwrap(), Kind::Album("noodah005".into(), "champion-story-3464008".into()));
        assert_eq!(target("https://audiomack.com/audiomack-africa/playlist/afro-hip-hop").unwrap(), Kind::Playlist("audiomack-africa".into(), "afro-hip-hop".into()));
        assert!(target("https://audiomack.com/khan-bhaini").is_err());
        assert!(target("https://audiomack.com/a/song/../x").is_err());
    }

    #[test]
    fn oauth_and_media() {
        let h = oauth_header("https://api.audiomack.com/v1/music/play/123", &[("hq", "true")], 1700000000, "nonce1");
        assert!(h.starts_with("OAuth "));
        assert!(h.contains(r#"oauth_consumer_key="audiomack-web""#));
        assert!(h.contains("oauth_signature="));

        let r = json!({"id": 111397916, "title": "December", "artist": "Khan Bhaini", "duration": "126", "image": "https://i.audiomack.com/x.webp", "private": "no"});
        let m = song_media(&r, "https://music.audiomack.com/hq/khan-bhaini/december-2.m4a?Expires=1", "https://audiomack.com/khan-bhaini/song/december-2").unwrap();
        assert_eq!((m.id.as_str(), m.title.as_str(), m.duration, m.formats[0].ext.as_str()), ("111397916", "December", Some(126), "m4a"));

        let priv_r = json!({"id": 1, "private": "yes"});
        assert!(song_media(&priv_r, "https://x.mp3", "p").unwrap_err().contains("private"));
        let prem_r = json!({"id": 2, "premium_user_only": true});
        assert!(song_media(&prem_r, "https://x.mp3", "p").unwrap_err().contains("Audiomack+"));
    }

    #[test]
    fn album_and_playlist_entries() {
        let album = json!({"id": 102388942, "title": "Champion Story", "tracks": [
            {"title": "Around Me", "url_slug": "around-me-8117513", "uploader_url_slug": "noodah005"}
        ]});
        let p = collection(&album, "noodah005", "fallback").unwrap();
        assert_eq!((p.id.as_str(), p.title.as_str(), p.entries.len()), ("102388942", "Champion Story", 1));
        assert_eq!(p.entries[0].url, "https://audiomack.com/noodah005/song/around-me-8117513");

        let pl = json!({"id": "3012553", "title": "Afro Hip-Hop", "tracks": [
            {"title": "Mafia Boss", "url_slug": "mafia-boss-1715450", "uploader": {"url_slug": "toxic-lyrikali"}}
        ]});
        let p2 = collection(&pl, "audiomack-africa", "fallback").unwrap();
        assert_eq!(p2.entries[0].url, "https://audiomack.com/toxic-lyrikali/song/mafia-boss-1715450");
    }
}
