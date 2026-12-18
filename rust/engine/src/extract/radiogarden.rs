//! Radio Garden stations (`radio.garden/listen/<slug>/<id>`): the station's own live stream,
//! recorded by the direct-file downloader until it is stopped (see `download::sequential`).
//!
//! `radio.garden/api/ara/content/channel/<id>` gives the station name and place, and
//! `radio.garden/api/ara/content/listen/<id>/channel.mp3` redirects to the station's stream.
//! The API sits behind Cloudflare, so requests carry an honest tool User-Agent (as for Rumble).
//! Checked live on 2026-12-15: channel zG0u6xF1 ("24/7 Jazz Radio", London) redirected to an
//! Icecast-style stream.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};

pub const NAME: &str = "radiogarden";
const UA: (&str, &str) = ("User-Agent", "download-engine/0.1");

pub fn matches(host: &str) -> bool {
    matches!(host, "radio.garden" | "www.radio.garden")
}

/// The channel id from `/listen/<slug>/<id>`.
fn channel_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        ["listen", _, id] | ["listen", id] if id.bytes().all(|b| b.is_ascii_alphanumeric()) => Some(id.to_string()),
        _ => None,
    }
}

/// File extension for a stream's content type (radio streams are mostly MP3 or AAC).
fn ext_for(content_type: &str) -> &'static str {
    match content_type.split(';').next().unwrap_or("").trim() {
        "audio/aac" | "audio/aacp" | "audio/x-aac" => "aac",
        "audio/ogg" | "application/ogg" => "ogg",
        _ => "mp3",
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = channel_id(url).ok_or("Unsupported Radio Garden link: expected radio.garden/listen/<station>/<id>")?;
    let c = http.get_json(&format!("https://radio.garden/api/ara/content/channel/{id}"), &[UA])?;
    let d = &c["data"];
    let title = d["title"].as_str().ok_or("This Radio Garden station was not found")?;
    let listen = format!("https://radio.garden/api/ara/content/listen/{id}/channel.mp3");
    // Open the stream once to learn its type; the body is not read.
    let s = http.open(&listen, &[("User-Agent".into(), UA.1.into())], None)?;
    if s.status >= 400 {
        return Err(format!("This radio station's stream is offline (HTTP {})", s.status));
    }
    let place = [d["place"]["title"].as_str(), d["country"]["title"].as_str()].into_iter().flatten().collect::<Vec<_>>().join(", ");
    let mut f = file_format("stream", &listen, ext_for(&s.content_type));
    f.headers.push(("User-Agent".into(), UA.1.into()));
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: title.to_string(),
        uploader: (!place.is_empty()).then_some(place),
        duration: None,
        extractor: NAME.into(),
        webpage_url: format!("https://radio.garden/listen/_/{id}"),
        thumbnail: None,
        formats: vec![f],
        subtitles: vec![],
        filename: None, live: true,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn links() {
        assert!(super::matches("radio.garden"));
        assert_eq!(super::channel_id("https://radio.garden/listen/24-7-jazz-radio/zG0u6xF1").as_deref(), Some("zG0u6xF1"));
        assert_eq!(super::channel_id("https://radio.garden/listen/zG0u6xF1").as_deref(), Some("zG0u6xF1"));
        assert_eq!(super::channel_id("https://radio.garden/visit/london/0eZoYyEW"), None);
        assert_eq!(super::ext_for("audio/aacp"), "aac");
        assert_eq!(super::ext_for("audio/mpeg; charset=x"), "mp3");
    }
}
