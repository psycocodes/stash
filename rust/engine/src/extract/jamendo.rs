//! Jamendo (free Creative Commons music): tracks (`jamendo.com/track/<id>/…`,
//! `licensing.jamendo.com/<lang>/track/<id>`) and albums (`jamendo.com/album/<id>/…`).
//!
//! Metadata comes from the site's own `/api/<kind>s?id[]=<id>` endpoint, which answers 403 unless the
//! request carries the web player's `X-Jam-Call: $<sha1(path + rand)>*<rand>~` header (no account or
//! key involved). Audio is served without a signature from `prod-1.storage.jamendo.com/?trackid=<id>&format=…`.
//! Independent implementation; yt-dlp's `jamendo.py` (Unlicense) was read for the endpoints.
//! Checked live on 2026-12-15: track 196219 (flac 12,128,898 bytes, mp32 4,887,978, mp31 2,548,224)
//! and album 121486 (12 tracks).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use serde_json::Value;

pub const NAME: &str = "jamendo";

pub fn matches(host: &str) -> bool {
    matches!(host, "jamendo.com" | "www.jamendo.com" | "licensing.jamendo.com")
}

/// `("track" | "album", id)` from a page URL.
fn target(url: &str) -> Option<(&'static str, String)> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    // licensing.jamendo.com puts a language first: /en/track/<id>/…
    let i = segs.iter().position(|s| matches!(*s, "track" | "album"))?;
    let id = segs.get(i + 1).filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))?;
    Some((if segs[i] == "track" { "track" } else { "album" }, id.to_string()))
}

/// The web player's call: `ids` of one `kind`, with its request signature.
fn api(http: &Http, kind: &str, ids: &[String]) -> Result<Vec<Value>, String> {
    let path = format!("/api/{kind}s");
    let rand = format!("0.{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos()));
    let hash = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA1_FOR_LEGACY_USE_ONLY, format!("{path}{rand}").as_bytes());
    let hex: String = hash.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    let query: String = ids.iter().map(|id| format!("id[]={id}")).collect::<Vec<_>>().join("&");
    let v = http.get_json(&format!("https://www.jamendo.com{path}?{query}"), &[("X-Jam-Call", &format!("${hex}*{rand}~"))])?;
    v.as_array().cloned().ok_or_else(|| format!("Jamendo did not return this {kind}"))
}

fn track_media(t: &Value, artist: Option<String>) -> Result<Media, String> {
    let id = t["id"].as_u64().ok_or("Jamendo returned a track without an id")?.to_string();
    if t["status"]["available"].as_bool() == Some(false) {
        return Err("This Jamendo track is not available".into());
    }
    let stream = |format: &str| format!("https://prod-1.storage.jamendo.com/?trackid={id}&format={format}");
    // Nominal bitrates, only to rank the formats: lossless FLAC, MP3 VBR (~190 kb/s), MP3 96 kb/s.
    let formats = [("flac", "flac", 900_000), ("mp32", "mp3", 190_000), ("mp31", "mp3", 96_000)]
        .into_iter()
        .map(|(f, ext, bitrate)| {
            let mut fmt = file_format(f, &stream(f), ext);
            fmt.bitrate = Some(bitrate);
            fmt
        })
        .collect();
    Ok(Media {
        title: t["name"].as_str().unwrap_or(&id).to_string(),
        uploader: artist,
        duration: t["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: format!("https://www.jamendo.com/track/{id}"),
        thumbnail: t["albumId"].as_u64().map(|a| format!("https://usercontent.jamendo.com?type=album&id={a}&width=300&trackid={id}")),
        formats,
        subtitles: vec![],
        filename: None, live: false,
        id,
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (kind, id) = target(url).ok_or("Unsupported Jamendo link: expected jamendo.com/track/<id> or /album/<id>")?;
    let item = api(http, kind, &[id.clone()])?.into_iter().next().ok_or(format!("This Jamendo {kind} was not found"))?;
    let artist = |a: &Value| a.as_u64().and_then(|a| api(http, "artist", &[a.to_string()]).ok()?.first()?["name"].as_str().map(str::to_string));
    if kind == "track" {
        return Ok(Extracted::Media(track_media(&item, artist(&item["artistId"]))?));
    }
    let ids: Vec<String> = item["tracks"].as_array().into_iter().flatten().filter_map(|t| t["id"].as_u64()).map(|t| t.to_string()).collect();
    if ids.is_empty() {
        return Err("This Jamendo album has no tracks".into());
    }
    // Track names in one call, for the entry titles; the entries still work without them.
    let names: Vec<Value> = api(http, "track", &ids).unwrap_or_default();
    let name = |id: &str| names.iter().find(|t| t["id"].as_u64().map(|n| n.to_string()).as_deref() == Some(id))?["name"].as_str().map(str::to_string);
    Ok(Extracted::Playlist(Playlist {
        title: item["name"].as_str().unwrap_or(&id).to_string(),
        extractor: NAME.into(),
        entries: ids.iter().map(|t| PlaylistEntry { kind: None, url: format!("https://www.jamendo.com/track/{t}"), title: name(t), thumbnail: None, duration: None }).collect(),
        id,
        thumbnail: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::{matches, target};

    #[test]
    fn links() {
        assert!(matches("www.jamendo.com") && matches("licensing.jamendo.com") && !matches("storage.jamendo.com"));
        assert_eq!(target("https://www.jamendo.com/track/196219/stories-from-emona-i"), Some(("track", "196219".into())));
        assert_eq!(target("https://www.jamendo.com/track/196219"), Some(("track", "196219".into())));
        assert_eq!(target("https://licensing.jamendo.com/en/track/1496667/energetic-rock"), Some(("track", "1496667".into())));
        assert_eq!(target("https://www.jamendo.com/album/121486/duck-on-cover"), Some(("album", "121486".into())));
        assert_eq!(target("https://www.jamendo.com/artist/340652/maya-filipic"), None);
        assert_eq!(target("https://www.jamendo.com/track/abc"), None);
    }

    #[test]
    fn track_formats() {
        let t = serde_json::json!({"id": 196219, "albumId": 29279, "name": "Stories from Emona I", "duration": 210, "status": {"available": true}});
        let m = super::track_media(&t, Some("Maya Filipič".into())).unwrap();
        let ids: Vec<&str> = m.formats.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["flac", "mp32", "mp31"]);
        assert_eq!(m.formats[0].url, "https://prod-1.storage.jamendo.com/?trackid=196219&format=flac");
        assert_eq!((m.duration, m.uploader.as_deref()), (Some(210), Some("Maya Filipič")));
        assert!(super::track_media(&serde_json::json!({"id": 1, "status": {"available": false}}), None).is_err());
    }
}
