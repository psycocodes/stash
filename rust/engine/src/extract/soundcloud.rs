//! SoundCloud tracks, sets (playlists) and artist pages through the public api-v2 with the web
//! player's client id, which the site publishes in its JavaScript (fetched at run time, no login).
//!
//! Independent implementation; yt-dlp's `soundcloud.py` (Unlicense) was read for the client-id
//! discovery, the transcoding model and which presets are usable. Verified live on 2026-12-15.
//! Go+-only tracks expose a 30-second preview and fail honestly; DRM-protected streams are skipped.

use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol};
use regex::Regex;
use serde_json::Value;
use std::sync::Mutex;

pub const NAME: &str = "soundcloud";

const API: &str = "https://api-v2.soundcloud.com";

static CLIENT_ID: Mutex<Option<String>> = Mutex::new(None);

pub fn matches(host: &str) -> bool {
    matches!(host, "soundcloud.com" | "www.soundcloud.com" | "m.soundcloud.com" | "on.soundcloud.com" | "w.soundcloud.com")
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
            let cached = CLIENT_ID.lock().unwrap().clone();
            match cached {
                Some(id) if !fresh => id,
                _ => {
                    let id = fetch_client_id(http)?;
                    *CLIENT_ID.lock().unwrap() = Some(id.clone());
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

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (page, secret) = target(url);
    let d = api(http, &format!("{API}/resolve?url={}", enc(&page)))?;
    match d["kind"].as_str() {
        Some("track") => track(http, &d, url, secret.as_deref()),
        Some("playlist") | Some("system-playlist") => set(http, &d),
        Some("user") => user(http, &d),
        other => Err(format!("Unsupported SoundCloud page ({})", other.unwrap_or("unknown kind"))),
    }
}

fn track(http: &Http, d: &Value, url: &str, secret: Option<&str>) -> Result<Extracted, String> {
    let id = d["id"].to_string();
    let mut query = String::new();
    if let Some(t) = d["track_authorization"].as_str() {
        query.push_str(&format!("track_authorization={}", enc(t)));
    }
    if let Some(s) = secret {
        query.push_str(&format!("&secret_token={}", enc(s)));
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
        let codec = Regex::new(r#"codecs="([^"]+)""#).unwrap().captures(mime).map(|c| c[1].to_string());
        let aac = codec.as_deref().is_some_and(|c| c.starts_with("mp4a"));
        // "abr" presets are broken per yt-dlp; HLS other than AAC concatenates into odd containers.
        if preset.starts_with("abr") || hls && !aac {
            continue;
        }
        let s = match api(http, &format!("{turl}?{query}")) {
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
        let kbps = Regex::new(r"(\d+)k$").unwrap().captures(preset).and_then(|c| c[1].parse::<u64>().ok());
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
        filename: None,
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
            Some(PlaylistEntry { url: t["permalink_url"].as_str()?.to_string(), title: t["title"].as_str().map(str::to_string) })
        })
        .collect();
    Ok(Extracted::Playlist(Playlist {
        id: d["id"].to_string(),
        title: d["title"].as_str().unwrap_or("SoundCloud set").to_string(),
        extractor: NAME.into(),
        entries,
    }))
}

/// An artist page: their uploaded tracks, newest first (at most 2,000).
fn user(http: &Http, d: &Value) -> Result<Extracted, String> {
    let mut entries = Vec::new();
    let mut next = Some(format!("{API}/users/{}/tracks?limit=200&linked_partitioning=1", d["id"]));
    while let Some(u) = next.take() {
        let page = api(http, &u)?;
        for t in page["collection"].as_array().into_iter().flatten() {
            if let Some(p) = t["permalink_url"].as_str() {
                entries.push(PlaylistEntry { url: p.to_string(), title: t["title"].as_str().map(str::to_string) });
            }
        }
        next = page["next_href"].as_str().filter(|_| entries.len() < 2000).map(str::to_string);
    }
    Ok(Extracted::Playlist(Playlist {
        id: d["id"].to_string(),
        title: d["username"].as_str().unwrap_or("SoundCloud artist").to_string(),
        extractor: NAME.into(),
        entries,
    }))
}

#[cfg(test)]
mod tests {
    use super::target;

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
