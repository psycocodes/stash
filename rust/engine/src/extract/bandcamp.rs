//! Bandcamp tracks and albums (<artist>.bandcamp.com/track/… and /album/…).
//!
//! Independent implementation; yt-dlp's `bandcamp.py` (Unlicense) was read for where the page
//! keeps its data (the `data-tralbum` attribute). Only the free 128 kbps MP3 stream the page
//! plays is available; tracks that are purchase-only fail honestly. Verified live on 2026-12-15.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "bandcamp";

pub fn matches(host: &str) -> bool {
    host.ends_with(".bandcamp.com")
}

/// The page's `data-tralbum` JSON (HTML-escaped inside the attribute).
pub fn tralbum(html: &str) -> Option<Value> {
    let c = Regex::new(r#"data-tralbum\s*=\s*(?:"([^"]+)"|'([^']+)')"#).unwrap().captures(html)?;
    let raw = c.get(1).or(c.get(2))?.as_str();
    serde_json::from_str(&ytdlp_utils::unescape_html(raw)).ok()
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let page = http.get(url, &[])?;
    if page.status >= 400 {
        return Err(format!("Bandcamp answered HTTP {} for this link", page.status));
    }
    let d = tralbum(&page.body).ok_or("This Bandcamp page has no track or album player")?;
    let artist = d["artist"].as_str().map(str::to_string);
    let base = url::Url::parse(url).map_err(|e| e.to_string())?;
    let tracks = d["trackinfo"].as_array().cloned().unwrap_or_default();
    let thumb = d["art_id"].as_u64().map(|a| format!("https://f4.bcbits.com/img/a{a}_10.jpg"));
    if d["item_type"].as_str() == Some("album") {
        // The album slug from the URL, as yt-dlp reports it; the numeric id when the URL has none.
        let slug = base.path_segments().and_then(|mut p| (p.next() == Some("album")).then(|| p.next()).flatten()).filter(|s| !s.is_empty()).map(str::to_string);
        return Ok(Extracted::Playlist(Playlist {
            id: slug.unwrap_or_else(|| d["id"].to_string()),
            title: d.pointer("/current/title").and_then(Value::as_str).unwrap_or("Bandcamp album").to_string(),
            extractor: NAME.into(),
            entries: tracks
                .iter()
                .filter_map(|t| {
                    Some(PlaylistEntry {
                        url: base.join(t["title_link"].as_str()?).ok()?.to_string(),
                        title: t["title"].as_str().map(str::to_string),
                        thumbnail: thumb.clone(),
                        duration: t["duration"].as_f64().map(|s| s.round() as u64),
                        kind: Some("audio".into()),
                    })
                })
                .collect(),
            thumbnail: thumb,
        }));
    }
    let t = tracks.first().ok_or("This Bandcamp page lists no track")?;
    let stream = t.pointer("/file/mp3-128").and_then(Value::as_str).ok_or("This Bandcamp track cannot be streamed for free; only buyers can download it")?;
    let title = t["title"].as_str().unwrap_or("Bandcamp track").to_string();
    let track_artist = t["artist"].as_str().map(str::to_string).or(artist);
    let mut f = file_format("mp3-128", stream, "mp3");
    f.bitrate = Some(128_000);
    Ok(Extracted::Media(Media {
        id: t["track_id"].to_string(),
        title: match &track_artist {
            Some(a) => format!("{a} - {title}"),
            None => title,
        },
        uploader: track_artist,
        duration: t["duration"].as_f64().map(|s| s.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: thumb,
        formats: vec![f],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_tralbum() {
        let html = r#"<script data-tralbum="{&quot;item_type&quot;:&quot;track&quot;,&quot;trackinfo&quot;:[{&quot;title&quot;:&quot;Lanius (Battle)&quot;,&quot;file&quot;:{&quot;mp3-128&quot;:&quot;https://t4.bcbits.com/stream/x&quot;}}]}"></script>"#;
        let d = super::tralbum(html).unwrap();
        assert_eq!(d["trackinfo"][0]["file"]["mp3-128"], "https://t4.bcbits.com/stream/x");
    }
}
