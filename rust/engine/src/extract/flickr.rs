//! Flickr videos (`flickr.com/photos/<user>/<id>`): the public REST API gives the title, owner and
//! duration (`flickr.photos.getInfo`) and the progressive MP4 renditions (`flickr.video.getStreamInfo`,
//! which needs the photo's secret). Photos, albums and `flic.kr` short links are not supported.
//!
//! Independent implementation; yt-dlp's `flickr.py` (Unlicense) was read for the endpoints, the
//! API key bootstrap (`hermes_error_beacon.gne`) and the field names. UNVERIFIED: the key bootstrap
//! answered 200 on 2026-12-15, but `api.flickr.com` answered 502 Bad Gateway to this client and to
//! yt-dlp for the test photo, so no API response was seen.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;

pub const NAME: &str = "flickr";

const API: &str = "https://api.flickr.com/services/rest/";

pub fn matches(host: &str) -> bool {
    matches!(host, "flickr.com" | "www.flickr.com" | "secure.flickr.com")
}

/// The photo id from `flickr.com/photos/<user>/<id>`; the user segment may contain `@`.
fn photo_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        ["photos", user, id, ..] if !user.is_empty() && !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => Some(id.to_string()),
        _ => None,
    }
}

fn num(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = photo_id(url).ok_or("Unsupported Flickr link: expected flickr.com/photos/<user>/<id>")?;
    let key = http.get_json("https://www.flickr.com/hermes_error_beacon.gne", &[])?["site_key"]
        .as_str()
        .ok_or("Flickr did not return an API key")?
        .to_string();
    // Hex key, digit id and hex secret need no escaping.
    let call = |method: &str, extra: &str| -> Result<Value, String> {
        let v = http.get_json(&format!("{API}?method=flickr.{method}&api_key={key}&format=json&nojsoncallback=1&photo_id={id}{extra}"), &[])?;
        if v["stat"].as_str() != Some("ok") {
            return Err(format!("Flickr says: {}", v["message"].as_str().unwrap_or("unknown error")));
        }
        Ok(v)
    };

    let info = call("photos.getInfo", "")?;
    let p = &info["photo"];
    if p["media"].as_str() != Some("video") {
        return Err("This Flickr item is a photo, not a video".into());
    }
    let secret = p["secret"].as_str().unwrap_or_default();
    let streams = call("video.getStreamInfo", &format!("&secret={secret}"))?;

    let mut formats = Vec::new();
    for s in streams["streams"]["stream"].as_array().into_iter().flatten() {
        let Some(src) = s["_content"].as_str() else { continue };
        // The type is a label such as "orig", "720p" or "100"; the height is only known from "NNNp".
        let kind = s["type"].to_string().trim_matches('"').to_string();
        let mut f = file_format(&kind, src, "mp4");
        f.height = kind.strip_suffix('p').and_then(|h| h.parse().ok());
        formats.push(f);
    }
    if formats.is_empty() {
        return Err("Flickr returned no video streams for this item".into());
    }

    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: p["title"]["_content"].as_str().unwrap_or(&id).to_string(),
        uploader: p["owner"]["realname"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
        duration: num(&p["video"]["duration"]),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: None,
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::photo_id;

    #[test]
    fn links() {
        assert_eq!(photo_id("http://www.flickr.com/photos/forestwander-nature-pictures/5645318632/in/photostream/").as_deref(), Some("5645318632"));
        assert_eq!(photo_id("https://www.flickr.com/photos/10922353@N03/5645318632/").as_deref(), Some("5645318632"));
        assert_eq!(photo_id("https://www.flickr.com/photos/someone/albums/72157"), None);
        assert_eq!(photo_id("https://flic.kr/p/abc"), None);
    }
}
