//! Audius tracks, playlists and albums, and artist pages (their tracks as a playlist), through the
//! public API at api.audius.co. The audio is the public MP3 from the API's `/stream` route, which
//! redirects to storage and is followed at download time. No sign-in, and nothing is unlocked: a
//! track the artist gates (paid, token- or follow-gated) or the API will not stream fails with that
//! reason.
//!
//! Independent implementation written against the live API. Verified live on 2026-12-15: the track
//! `audius.co/mishelrisk/baila-rixx-1` (resolve; stream 302 to a creator node, 307 to storage, then
//! 206 `audio/mpeg`), the playlist `audius.co/geekmyth/playlist/nwo-hits` (62 tracks, as its
//! `track_count` says) and the artist `audius.co/mishelrisk` (its tracks paged with `offset`).
//! UNVERIFIED: a stream-gated track, since none was among the 100 trending tracks checked.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry, first_thumbnail};
use serde_json::Value;

pub const NAME: &str = "audius";

const API: &str = "https://api.audius.co/v1";
/// Every API call names the app, as the API asks. A fixed value, not a user's.
const APP_NAME: &str = "download-engine";
/// Track listings are fetched this many at a time; an artist page stops at `MAX_ENTRIES`.
const PAGE: usize = 100;
const MAX_ENTRIES: usize = 2000;

pub fn matches(host: &str) -> bool {
    matches!(host, "audius.co" | "www.audius.co")
}

#[derive(Debug, PartialEq)]
enum Kind {
    Track,
    Playlist,
    Artist,
}

/// What the page is, from its path: `/<artist>/<track>`, `/<artist>/playlist/<slug>`,
/// `/<artist>/album/<slug>`, or `/<artist>`.
fn kind(url: &str) -> Result<Kind, String> {
    let u = url::Url::parse(url).map_err(|_| format!("Not an Audius link: {url}"))?;
    let path: Vec<&str> = u.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect()).unwrap_or_default();
    match path.as_slice() {
        [_] => Ok(Kind::Artist),
        [_, _] => Ok(Kind::Track),
        [_, "playlist" | "album", _] => Ok(Kind::Playlist),
        _ => Err("Unsupported Audius link: expected a track (audius.co/<artist>/<track>), a playlist or album (audius.co/<artist>/playlist/<slug>) or an artist page (audius.co/<artist>)".into()),
    }
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// GET an API path with `app_name` added; a 404 becomes a plain message.
fn api(http: &Http, path: &str) -> Result<Value, String> {
    let sep = if path.contains('?') { '&' } else { '?' };
    let page = http.get(&format!("{API}{path}{sep}app_name={APP_NAME}"), &[])?;
    match page.status {
        404 => Err("Audius says this page or track does not exist, or it was removed".into()),
        s if s >= 400 => Err(format!("Audius answered HTTP {s}")),
        _ => serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from Audius: {e}")),
    }
}

/// The entity the page names, from `/resolve` (which redirects to it). Playlists come back as a one-item list.
fn resolve(http: &Http, page: &str) -> Result<Value, String> {
    let mut body = api(http, &format!("/resolve?url={}", enc(page)))?;
    let d = match body["data"].take() {
        Value::Array(items) => items.into_iter().next().unwrap_or(Value::Null),
        other => other,
    };
    if d.is_null() {
        Err("Audius returned no data for this page".into())
    } else {
        Ok(d)
    }
}

fn user_name(u: &Value) -> Option<String> {
    u["name"].as_str().filter(|s| !s.is_empty()).or(u["handle"].as_str()).map(str::to_string)
}

fn permalink_url(d: &Value) -> Option<String> {
    d["permalink"].as_str().map(|p| format!("https://audius.co{p}"))
}

fn track(d: &Value, page: &str) -> Result<Extracted, String> {
    if d["is_stream_gated"].as_bool() == Some(true) || !d["stream_conditions"].is_null() {
        return Err("This Audius track is stream-gated: its artist sets conditions (such as a purchase or a token) before it plays. Gated tracks are not downloaded".into());
    }
    if d["is_streamable"] == false || d["access"]["stream"] == false {
        return Err("Audius does not offer this track as a stream".into());
    }
    let id = d["id"].as_str().ok_or("Audius track has no id")?.to_string();
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: d["title"].as_str().unwrap_or("Audius track").to_string(),
        uploader: user_name(&d["user"]),
        duration: d["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: permalink_url(d).unwrap_or_else(|| page.to_string()),
        thumbnail: d["artwork"]["1000x1000"].as_str().map(str::to_string),
        formats: vec![file_format("stream", &format!("{API}/tracks/{id}/stream?app_name={APP_NAME}"), "mp3")],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

/// The tracks of one list response (`data` is an array of track objects).
fn listed(body: &mut Value) -> Result<Vec<Value>, String> {
    match body["data"].take() {
        Value::Array(items) => Ok(items),
        _ => Err("Audius returned no track list".into()),
    }
}

fn to_entries(items: &[Value]) -> impl Iterator<Item = PlaylistEntry> + '_ {
    items.iter().filter_map(|t| {
        permalink_url(t).map(|url| PlaylistEntry { kind: None,
            url,
            title: t["title"].as_str().map(str::to_string),
            thumbnail: t["artwork"]["1000x1000"].as_str().map(str::to_string),
            duration: t["duration"].as_u64(),
        })
    })
}

/// A playlist's tracks come in one response (the endpoint ignores `limit` and `offset`).
fn playlist(http: &Http, d: &Value) -> Result<Extracted, String> {
    let id = d["id"].as_str().ok_or("Audius playlist has no id")?.to_string();
    let items = listed(&mut api(http, &format!("/playlists/{id}/tracks"))?)?;
    Ok(Extracted::Playlist(Playlist {
        title: d["playlist_name"].as_str().unwrap_or("Audius playlist").to_string(),
        extractor: NAME.into(),
        thumbnail: d["artwork"]["1000x1000"].as_str().map(str::to_string),
        entries: to_entries(&items).collect(),
        id,
    }))
}

/// An artist's tracks, `PAGE` at a time with `offset`, until an empty page or `MAX_ENTRIES`.
fn artist(http: &Http, d: &Value) -> Result<Extracted, String> {
    let id = d["id"].as_str().ok_or("Audius artist has no id")?.to_string();
    let (mut entries, mut offset) = (Vec::new(), 0);
    loop {
        let items = listed(&mut api(http, &format!("/users/{id}/tracks?limit={PAGE}&offset={offset}"))?)?;
        if items.is_empty() || entries.len() >= MAX_ENTRIES {
            break;
        }
        offset += items.len();
        entries.extend(to_entries(&items));
    }
    Ok(Extracted::Playlist(Playlist {
        title: user_name(d).unwrap_or_else(|| "Audius artist".into()),
        extractor: NAME.into(),
        thumbnail: first_thumbnail(&entries),
        entries,
        id,
    }))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let page = url.split(['?', '#']).next().unwrap_or(url);
    let k = kind(page)?;
    let d = resolve(http, page)?;
    match k {
        Kind::Track => track(&d, page),
        Kind::Playlist => playlist(http, &d),
        Kind::Artist => artist(http, &d),
    }
}

#[cfg(test)]
mod tests {
    use super::{kind, Kind};

    #[test]
    fn page_kinds() {
        assert_eq!(kind("https://audius.co/mishelrisk/baila-rixx-1"), Ok(Kind::Track));
        assert_eq!(kind("https://www.audius.co/geekmyth/playlist/nwo-hits"), Ok(Kind::Playlist));
        assert_eq!(kind("https://audius.co/Audius/album/some-album"), Ok(Kind::Playlist));
        assert_eq!(kind("https://audius.co/mishelrisk/"), Ok(Kind::Artist));
        assert!(kind("https://audius.co/").is_err());
        assert!(kind("https://audius.co/a/b/c/d").is_err());
        assert!(kind("https://audius.co/a/b/c").is_err());
    }
}
