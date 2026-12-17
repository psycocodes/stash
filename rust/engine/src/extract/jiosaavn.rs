//! JioSaavn songs (`/song/<slug>/<id>`, `/s/song/…/<id>`), albums (`/album/<slug>/<id>`) and playlists
//! (`/featured/<slug>/<id>`, `/s/playlist/<hash>/<slug>/<id>`). A song's audio is the stream URL the
//! server grants for the song's encrypted media URL, at 320 kbps when the song flags it and at 128
//! kbps; the decryption stays on the server and nothing is decrypted here. Albums and playlists
//! expand to their songs' page links. Artist pages and shows are not supported.
//!
//! Independent implementation; yt-dlp's `jiosaavn.py` (Unlicense) was read for the endpoints.
//! Verified live on 2026-12-15: the song `https://www.jiosaavn.com/song/leja-re/OQsEfQFVUXk` (128
//! kbps request granted a 160 kbps file, so the tier is the request, not the file; 320 kbps granted,
//! and its first 1001 bytes were `audio/mp4`), the album `https://www.jiosaavn.com/album/leja-re/JJ5iHieydCk_`
//! (one song), and the playlist `https://www.jiosaavn.com/featured/taaza-tunes/Me5RridRfDk_` (first
//! page of 50). Unverified: playlists longer than one page, and the answer for JioSaavn Pro or
//! region-locked songs (no such song was found to test).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use url::Url;

pub const NAME: &str = "jiosaavn";

const API: &str = "https://www.jiosaavn.com/api.php";
/// Songs per page of a playlist, as the API serves it (`n=50`).
const PAGE: u64 = 50;
const FORM: &[(&str, &str)] = &[("Content-Type", "application/x-www-form-urlencoded")];

/// Small thumbnails (`-150x150.jpg`) are served at 500x500 by the same path.
static SIZE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-\d+x\d+\.").unwrap());

#[derive(Debug, PartialEq)]
enum Kind {
    Song,
    Album,
    Playlist,
}

pub fn matches(host: &str) -> bool {
    matches!(host, "jiosaavn.com" | "www.jiosaavn.com" | "saavn.com" | "www.saavn.com")
}

/// The link's kind and id: the last path segment, which is the id the API takes as `token`.
fn classify(url: &str) -> Option<(Kind, String)> {
    let u = Url::parse(url).ok()?;
    let seg: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let (kind, id) = match seg.as_slice() {
        ["song", _, id] | ["s", "song", _, _, _, id] => (Kind::Song, id),
        ["album", _, id] => (Kind::Album, id),
        ["featured", _, id] | ["s", "playlist", _, _, id] => (Kind::Playlist, id),
        _ => return None,
    };
    Some((kind, id.to_string()))
}

/// A string field, HTML entities decoded (titles carry `&quot;`), or `None` when empty.
fn text(v: &Value) -> Option<String> {
    v.as_str().map(|s| ytdlp_utils::unescape_html(s).trim().to_string()).filter(|s| !s.is_empty())
}

/// A number that the API sends either as JSON number or as a string (`"duration": "205"`).
fn num(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

fn webapi(http: &Http, kind: &str, token: &str, extra: &[(&str, &str)]) -> Result<Value, String> {
    let mut query = vec![("__call", "webapi.get"), ("_format", "json"), ("_marker", "0"), ("ctx", "web6dot0"), ("type", kind), ("token", token)];
    query.extend_from_slice(extra);
    let u = Url::parse_with_params(API, query).map_err(|e| e.to_string())?;
    http.get_json(u.as_str(), &[])
}

/// The stream URL granted at `bitrate` (kbps), or `None` when the server grants nothing (Pro,
/// region, or an unreadable answer). Network failures are errors.
fn stream(http: &Http, media: &str, bitrate: &str) -> Result<Option<String>, String> {
    let body = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("__call", "song.generateAuthToken")
        .append_pair("_format", "json")
        .append_pair("bitrate", bitrate)
        .append_pair("url", media)
        .finish();
    let page = http.post(API, FORM, &body)?;
    let Ok(v) = serde_json::from_str::<Value>(&page.body) else { return Ok(None) };
    Ok(v["auth_url"].as_str().filter(|s| !s.is_empty()).map(str::to_string))
}

fn extract_song(http: &Http, id: &str, url: &str) -> Result<Extracted, String> {
    let data = webapi(http, "song", id, &[])?;
    let s = &data["songs"][0];
    let media = s["encrypted_media_url"].as_str().filter(|m| !m.is_empty()).ok_or("This JioSaavn song was not found or has no stream")?;
    let hq = s["320kbps"].as_str() == Some("true") || s["320kbps"].as_bool() == Some(true);
    let mut rates = vec![("128", 128_000u64)];
    if hq {
        rates.insert(0, ("320", 320_000));
    }
    let mut formats = Vec::new();
    for (tier, bitrate) in rates {
        if let Some(auth) = stream(http, media, tier)? {
            let mut f = file_format(tier, &auth, "m4a");
            // `file_format` names the codec "m4a"; `mp4a` is the AAC name the compat preset's check reads.
            f.acodec = Some("mp4a".into());
            f.bitrate = Some(bitrate);
            f.preferred = formats.is_empty();
            formats.push(f);
        }
    }
    if formats.is_empty() {
        return Err(match text(&data["rights"]["reason"]) {
            Some(reason) => format!("JioSaavn will not stream this song: {reason}"),
            None => "JioSaavn gave no stream for this song at 320 or 128 kbps; it may need JioSaavn Pro or be restricted in this region".into(),
        });
    }
    Ok(Extracted::Media(Media {
        id: s["id"].as_str().unwrap_or(id).to_string(),
        title: text(&s["song"]).unwrap_or_else(|| "JioSaavn song".into()),
        uploader: text(&s["primary_artists"]),
        duration: num(&s["duration"]),
        extractor: NAME.into(),
        webpage_url: s["perma_url"].as_str().unwrap_or(url).to_string(),
        thumbnail: s["image"].as_str().map(|i| SIZE.replace(i, "-500x500.").into_owned()),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

/// Page links of the songs in an album or playlist list; songs without a page link are skipped.
fn song_entries(songs: &Value) -> Vec<PlaylistEntry> {
    songs
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| Some(PlaylistEntry { kind: None, url: s["perma_url"].as_str().filter(|u| !u.is_empty())?.to_string(), title: text(&s["song"]), thumbnail: None, duration: None }))
        .collect()
}

fn extract_album(http: &Http, id: &str) -> Result<Extracted, String> {
    let data = webapi(http, "album", id, &[])?;
    let entries = song_entries(&data["songs"]);
    if entries.is_empty() {
        return Err("This JioSaavn album was not found or has no songs".into());
    }
    Ok(Extracted::Playlist(Playlist {
        id: id.to_string(),
        title: text(&data["title"]).unwrap_or_else(|| "JioSaavn album".into()),
        extractor: NAME.into(),
        entries,
        thumbnail: None,
    }))
}

fn extract_playlist(http: &Http, id: &str) -> Result<Extracted, String> {
    let first = webapi(http, "playlist", id, &[("p", "1"), ("n", "50")])?;
    let mut entries = song_entries(&first["songs"]);
    let total = num(&first["list_count"]).unwrap_or(0);
    for p in 2..=total.div_ceil(PAGE) {
        let page = p.to_string();
        let more = song_entries(&webapi(http, "playlist", id, &[("p", page.as_str()), ("n", "50")])?["songs"]);
        if more.is_empty() {
            break;
        }
        entries.extend(more);
    }
    if entries.is_empty() {
        return Err("This JioSaavn playlist was not found or has no songs".into());
    }
    Ok(Extracted::Playlist(Playlist {
        id: id.to_string(),
        title: text(&first["listname"]).unwrap_or_else(|| "JioSaavn playlist".into()),
        extractor: NAME.into(),
        entries,
        thumbnail: None,
    }))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (kind, id) = classify(url).ok_or(
        "Unsupported JioSaavn link: expected a song (jiosaavn.com/song/<slug>/<id>), an album (/album/<slug>/<id>) or a playlist (/featured/<slug>/<id>, /s/playlist/…)",
    )?;
    match kind {
        Kind::Song => extract_song(http, &id, url),
        Kind::Album => extract_album(http, &id),
        Kind::Playlist => extract_playlist(http, &id),
    }
}

#[cfg(test)]
mod tests {
    use super::{classify, matches, Kind};

    #[test]
    fn links() {
        assert_eq!(classify("https://www.jiosaavn.com/song/leja-re/OQsEfQFVUXk"), Some((Kind::Song, "OQsEfQFVUXk".into())));
        assert_eq!(classify("https://www.jiosaavn.com/song/leja-re/OQsEfQFVUXk/"), Some((Kind::Song, "OQsEfQFVUXk".into())));
        assert_eq!(classify("https://www.saavn.com/s/song/hindi/Saathiya/O-Humdum-Suniyo-Re/KAMiazoCblU"), Some((Kind::Song, "KAMiazoCblU".into())));
        assert_eq!(classify("https://www.jiosaavn.com/album/96/buIOjYZDrNA_"), Some((Kind::Album, "buIOjYZDrNA_".into())));
        assert_eq!(classify("https://www.jiosaavn.com/featured/taaza-tunes/Me5RridRfDk_"), Some((Kind::Playlist, "Me5RridRfDk_".into())));
        assert_eq!(
            classify("https://www.jiosaavn.com/s/playlist/2279fbe391defa793ad7076929a2f5c9/mood-hindi/DVR,pFUOwyXqIp77B1JF,A__"),
            Some((Kind::Playlist, "DVR,pFUOwyXqIp77B1JF,A__".into()))
        );
        assert_eq!(classify("https://www.jiosaavn.com/song/leja-re"), None);
        assert_eq!(classify("https://www.jiosaavn.com/artist/krsna-songs/rYLBEve2z3U_"), None);
        assert_eq!(classify("https://www.jiosaavn.com/shows/himesh-reshammiya/Kr8fmfSN4vo_"), None);
    }

    #[test]
    fn hosts() {
        assert!(matches("www.jiosaavn.com"));
        assert!(matches("saavn.com"));
        assert!(!matches("jiosaavn.com.example.org"));
        assert!(!matches("notjiosaavn.com"));
    }
}
