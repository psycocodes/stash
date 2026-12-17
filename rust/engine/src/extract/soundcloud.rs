//! SoundCloud tracks, sets (playlists) and artist pages through the public api-v2 with the web
//! player's client id, which the site publishes in its JavaScript (fetched at run time, no login).
//!
//! Independent implementation; yt-dlp's `soundcloud.py` (Unlicense) was read for the client-id
//! discovery, the transcoding model and which presets are usable. Verified live on 2026-12-15.
//! Go+-only tracks expose a 30-second preview and fail honestly; DRM-protected streams are skipped.

use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol, first_thumbnail};
use regex::Regex;
use serde_json::Value;
use std::sync::{LazyLock, Mutex};

pub const NAME: &str = "soundcloud";

static CODEC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"codecs="([^"]+)""#).unwrap());
static BITRATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)k$").unwrap());

const API: &str = "https://api-v2.soundcloud.com";

static CLIENT_ID: Mutex<Option<String>> = Mutex::new(None);
/// A stored client id is reused across runs for this long (a rejected one is refetched at once).
const CLIENT_ID_TTL: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

pub fn matches(host: &str) -> bool {
    matches!(host, "soundcloud.com" | "www.soundcloud.com" | "m.soundcloud.com" | "on.soundcloud.com" | "w.soundcloud.com" | "api.soundcloud.com" | "api-v2.soundcloud.com")
}

/// The client id from the newest script on soundcloud.com that carries one.
fn fetch_client_id(http: &Http) -> Result<String, String> {
    let home = http.get("https://soundcloud.com/", &[])?;
    let scripts: Vec<String> = Regex::new(r#"<script[^>]+src="([^"]+)""#).unwrap().captures_iter(&home.body).map(|c| c[1].to_string()).collect();
    let re = Regex::new(r#"client_id\s*:\s*"([0-9a-zA-Z]{32})""#).unwrap();
    for src in scripts.iter().rev() {
        if let Ok(js) = http.get(src, &[]) {
            if let Some(c) = re.captures(&js.body) {
                return Ok(c[1].to_string());
            }
        }
    }
    Err("Could not find SoundCloud's public client id; the site may have changed".into())
}

/// GET an api-v2 URL with the client id; on 401/403 the id is refreshed once.
fn api(http: &Http, url: &str) -> Result<Value, String> {
    for fresh in [false, true] {
        let id = {
            let cached = CLIENT_ID.lock().unwrap().clone().or_else(|| crate::persist::get("soundcloud.client_id", CLIENT_ID_TTL));
            match cached {
                Some(id) if !fresh => id,
                _ => {
                    let id = fetch_client_id(http)?;
                    *CLIENT_ID.lock().unwrap() = Some(id.clone());
                    crate::persist::put("soundcloud.client_id", &id);
                    id
                }
            }
        };
        let sep = if url.contains('?') { '&' } else { '?' };
        let page = http.get(&format!("{url}{sep}client_id={id}"), &[])?;
        match page.status {
            401 | 403 if !fresh => continue,
            404 => return Err("SoundCloud says this track or page does not exist (or it is private)".into()),
            s if s >= 400 => return Err(format!("SoundCloud answered HTTP {s}")),
            _ => return serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from SoundCloud: {e}")),
        }
    }
    Err("SoundCloud refused the client id".into())
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// The page URL the API should resolve (embeds carry it in `url=`), and a private link's token.
fn target(url: &str) -> (String, Option<String>) {
    let u = url::Url::parse(url).ok();
    let page = u
        .as_ref()
        .filter(|u| u.host_str() == Some("w.soundcloud.com"))
        .and_then(|u| u.query_pairs().find(|(k, _)| k == "url").map(|(_, v)| v.into_owned()))
        .unwrap_or_else(|| url.split(['?', '#']).next().unwrap_or(url).to_string());
    let secret = Regex::new(r"/(s-[0-9A-Za-z]+)/?$").unwrap().captures(&page).map(|c| c[1].to_string()).or_else(|| {
        u.and_then(|u| u.query_pairs().find(|(k, _)| k == "secret_token").map(|(_, v)| v.into_owned()))
    });
    (page, secret)
}

/// `url` with `pairs` set in its query, replacing any existing values of those keys.
fn with_query(url: &str, pairs: &[(&str, &str)]) -> String {
    let Ok(mut u) = url::Url::parse(url) else { return url.to_string() };
    let kept: Vec<(String, String)> = u.query_pairs().filter(|(k, _)| !pairs.iter().any(|(p, _)| p == k)).map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    u.query_pairs_mut().clear().extend_pairs(kept).extend_pairs(pairs);
    u.to_string()
}

/// An artist page's tab and the api-v2 listing behind it (yt-dlp's map; the bare page is "all").
fn user_tab(page: &str) -> Option<(String, &'static str, &'static str)> {
    let c = Regex::new(r"^https?://(?:(?:www|m)\.)?soundcloud\.com/([^/?#]+)(?:/(tracks|albums|sets|reposts|likes|spotlight|comments))?/?$").unwrap().captures(page)?;
    let (endpoint, label) = match c.get(2).map(|m| m.as_str()) {
        None => ("stream/users/{}", ""),
        Some("tracks") => ("users/{}/tracks", "Tracks"),
        Some("albums") => ("users/{}/albums", "Albums"),
        Some("sets") => ("users/{}/playlists", "Sets"),
        Some("reposts") => ("stream/users/{}/reposts", "Reposts"),
        Some("likes") => ("users/{}/likes", "Likes"),
        // Tracks the artist commented on (entries carry `track`).
        Some("comments") => ("users/{}/comments", "Comments"),
        _ => ("users/{}/spotlight", "Spotlight"),
    };
    Some((format!("https://soundcloud.com/{}", &c[1]), endpoint, label))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (page, secret) = target(url);
    let token: Vec<(&str, &str)> = secret.as_deref().map(|s| vec![("secret_token", s)]).unwrap_or_default();
    // api.soundcloud.com/{tracks,playlists,users}/ID (also the soundcloud%3Atracks%3AID form) skips resolve.
    let direct = Regex::new(r"^https?://api(?:-v2)?\.soundcloud\.com/(tracks|playlists|users)/(?:soundcloud(?::|%3A)\w+(?::|%3A))?(\d+)").unwrap().captures(&page);
    let (d, tab) = match &direct {
        Some(c) => (api(http, &with_query(&format!("{API}/{}/{}", &c[1], &c[2]), &token))?, None),
        None => match user_tab(&page) {
            Some((base, endpoint, label)) if !label.is_empty() => (api(http, &format!("{API}/resolve?url={}", enc(&base)))?, Some((endpoint, label))),
            Some((_, endpoint, _)) => (api(http, &format!("{API}/resolve?url={}", enc(&page)))?, Some((endpoint, ""))),
            None => (api(http, &format!("{API}/resolve?url={}", enc(&page)))?, None),
        },
    };
    match d["kind"].as_str() {
        Some("track") => track(http, &d, url, secret.as_deref()),
        Some("playlist") | Some("system-playlist") => set(http, &d),
        Some("user") => {
            let (endpoint, label) = tab.unwrap_or(("stream/users/{}", ""));
            user(http, &d, endpoint, label)
        }
        other => Err(format!("Unsupported SoundCloud page ({})", other.unwrap_or("unknown kind"))),
    }
}

fn track(http: &Http, d: &Value, url: &str, secret: Option<&str>) -> Result<Extracted, String> {
    let id = d["id"].to_string();
    // Private links' transcoding URLs already carry ?secret_token=; a second "?" makes SoundCloud 404.
    let mut query: Vec<(&str, &str)> = Vec::new();
    if let Some(t) = d["track_authorization"].as_str() {
        query.push(("track_authorization", t));
    }
    if let Some(s) = secret {
        query.push(("secret_token", s));
    }
    let mut formats: Vec<Format> = Vec::new();
    let (mut drm, mut previews, mut refused) = (false, 0, None);
    for t in d.pointer("/media/transcodings").and_then(Value::as_array).into_iter().flatten() {
        let (Some(turl), Some(preset)) = (t["url"].as_str(), t["preset"].as_str()) else { continue };
        let protocol = t.pointer("/format/protocol").and_then(Value::as_str).unwrap_or("progressive");
        let mime = t.pointer("/format/mime_type").and_then(Value::as_str).unwrap_or("");
        if protocol.starts_with("ctr-") || protocol.starts_with("cbc-") || protocol.contains("encrypted") {
            drm = true;
            continue;
        }
        let hls = protocol == "hls" || turl.contains("/hls");
        let codec = CODEC.captures(mime).map(|c| c[1].to_string());
        let aac = codec.as_deref().is_some_and(|c| c.starts_with("mp4a"));
        // "abr" presets are broken per yt-dlp; HLS other than AAC concatenates into odd containers.
        if preset.starts_with("abr") || hls && !aac {
            continue;
        }
        let s = match api(http, &with_query(turl, &query)) {
            Ok(s) => s,
            Err(e) => {
                refused = Some(e);
                continue;
            }
        };
        let Some(stream) = s["url"].as_str() else { continue };
        let snipped = t["snipped"].as_bool() == Some(true) || stream.contains("/preview/");
        previews += snipped as usize;
        let ext = if aac { "m4a".to_string() } else { ytdlp_utils::mimetype2ext(mime) };
        let kbps = BITRATE.captures(preset).and_then(|c| c[1].parse::<u64>().ok());
        formats.push(Format {
            id: format!("{}_{preset}", if hls { "hls" } else { "http" }),
            url: stream.to_string(),
            protocol: if hls { Protocol::Hls } else { Protocol::Https },
            ext: if ext.is_empty() { "mp3".into() } else { ext },
            vcodec: None,
            acodec: Some(codec.unwrap_or_else(|| preset.split('_').next().unwrap_or("mp3").to_string())),
            height: None,
            fps: None,
            bitrate: kbps.map(|k| k * 1000),
            filesize: None,
            language: None,
            preferred: !snipped,
            animated_gif: false,
            headers: vec![],
        });
    }
    if formats.is_empty() {
        return Err(if drm {
            "This SoundCloud track is DRM-protected; it cannot be downloaded".into()
        } else if d["policy"].as_str() == Some("BLOCK") {
            "This SoundCloud track is not available in your country".into()
        } else if let Some(e) = refused {
            format!("SoundCloud refused the audio stream for this track ({e})")
        } else {
            "This SoundCloud track offers no downloadable stream".into()
        });
    }
    if previews == formats.len() {
        return Err("SoundCloud only offers a 30-second preview of this track (Go+ subscribers only)".into());
    }
    formats.retain(|f| f.preferred);
    let user = d.pointer("/user/username").and_then(Value::as_str).map(str::to_string);
    Ok(Extracted::Media(Media {
        id,
        title: d["title"].as_str().unwrap_or("SoundCloud track").to_string(),
        uploader: user,
        duration: d["full_duration"].as_u64().or(d["duration"].as_u64()).map(|ms| (ms + 500) / 1000),
        extractor: NAME.into(),
        webpage_url: d["permalink_url"].as_str().unwrap_or(url).to_string(),
        thumbnail: d["artwork_url"].as_str().map(|a| a.replace("-large.", "-t500x500.")),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

/// Tracks of a set: the API inlines only the first few; the rest come by id.
fn set(http: &Http, d: &Value) -> Result<Extracted, String> {
    let tracks = d["tracks"].as_array().cloned().unwrap_or_default();
    let stub_ids: Vec<String> = tracks.iter().filter(|t| t["permalink_url"].is_null()).map(|t| t["id"].to_string()).collect();
    let mut full: Vec<Value> = Vec::new();
    for chunk in stub_ids.chunks(50) {
        if let Ok(Value::Array(a)) = api(http, &format!("{API}/tracks?ids={}", chunk.join(","))) {
            full.extend(a);
        }
    }
    let entries = tracks
        .iter()
        .filter_map(|t| {
            let t = if t["permalink_url"].is_null() { full.iter().find(|f| f["id"] == t["id"])? } else { t };
            Some(PlaylistEntry { kind: None,
                url: t["permalink_url"].as_str()?.to_string(),
                title: t["title"].as_str().map(str::to_string),
                thumbnail: t["artwork_url"].as_str().map(|a| a.replace("-large.", "-t500x500.")),
                duration: t["duration"].as_u64().map(|ms| (ms + 500) / 1000),
            })
        })
        .collect();
    Ok(Extracted::Playlist(Playlist {
        id: d["id"].to_string(),
        title: d["title"].as_str().unwrap_or("SoundCloud set").to_string(),
        extractor: NAME.into(),
        thumbnail: d["artwork_url"].as_str().map(|a| a.replace("-large.", "-t500x500.")),
        entries,
    }))
}

/// An artist page tab (`endpoint` has `{}` for the user id), newest first, at most 2,000 items.
/// Stream, repost and like listings wrap each item as {track} or {playlist}.
fn user(http: &Http, d: &Value, endpoint: &str, label: &str) -> Result<Extracted, String> {
    let mut entries = Vec::new();
    let mut next = Some(format!("{API}/{}?limit=200&linked_partitioning=1", endpoint.replace("{}", &d["id"].to_string())));
    while let Some(u) = next.take() {
        let page = api(http, &u)?;
        for e in page["collection"].as_array().into_iter().flatten() {
            let item = [e, &e["track"], &e["playlist"]].into_iter().find(|t| t["permalink_url"].is_string());
            if let Some(t) = item {
                entries.push(PlaylistEntry { kind: None,
                    url: t["permalink_url"].as_str().unwrap_or_default().to_string(),
                    title: t["title"].as_str().map(str::to_string),
                    thumbnail: t["artwork_url"].as_str().map(|a| a.replace("-large.", "-t500x500.")),
                    duration: t["duration"].as_u64().map(|ms| (ms + 500) / 1000),
                });
            }
        }
        next = page["next_href"].as_str().filter(|_| entries.len() < 2000).map(str::to_string);
    }
    let name = d["username"].as_str().unwrap_or("SoundCloud artist");
    Ok(Extracted::Playlist(Playlist {
        id: d["id"].to_string(),
        title: if label.is_empty() { name.to_string() } else { format!("{name} ({label})") },
        extractor: NAME.into(),
        thumbnail: first_thumbnail(&entries),
        entries,
    }))
}

#[cfg(test)]
mod tests {
    use super::{target, user_tab, with_query};

    #[test]
    fn queries_and_tabs() {
        assert_eq!(
            with_query("https://x/media/a/stream/hls?secret_token=s-1", &[("track_authorization", "t"), ("secret_token", "s-1")]),
            "https://x/media/a/stream/hls?track_authorization=t&secret_token=s-1"
        );
        assert_eq!(user_tab("https://soundcloud.com/a-b/sets").map(|t| (t.0, t.1)), Some(("https://soundcloud.com/a-b".into(), "users/{}/playlists")));
        assert_eq!(user_tab("https://soundcloud.com/a-b").map(|t| t.1), Some("stream/users/{}"));
        assert_eq!(user_tab("https://soundcloud.com/a-b/track-c"), None);
        assert_eq!(user_tab("https://soundcloud.com/a-b/comments").map(|t| t.1), Some("users/{}/comments"));
    }

    #[test]
    fn targets() {
        assert_eq!(target("https://soundcloud.com/a/b?in=x"), ("https://soundcloud.com/a/b".into(), None));
        assert_eq!(
            target("https://soundcloud.com/jaimemf/youtube-dl-test-video-a-y-baw/s-8Pjrp"),
            ("https://soundcloud.com/jaimemf/youtube-dl-test-video-a-y-baw/s-8Pjrp".into(), Some("s-8Pjrp".into()))
        );
        let w = "https://w.soundcloud.com/player/?url=https%3A%2F%2Fapi.soundcloud.com%2Fplaylists%2F922213810&secret_token=s-ziYey";
        assert_eq!(target(w), ("https://api.soundcloud.com/playlists/922213810".into(), Some("s-ziYey".into())));
    }
}
