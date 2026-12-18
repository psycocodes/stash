//! Medal.tv clips (`medal.tv/games/<game>/clips/<id>`). The public JSON at `medal.tv/api/content/<id>`
//! gives the source MP4 (`contentUrl`, a signed CDN link that redirects to the file). HLS
//! (`contentUrlHls`) is the fallback when no MP4 is listed; the social video URL is the last resort.
//! Private or deleted clips fail with the HTTP error from the API.
//!
//! Independent implementation; yt-dlp's `medaltv.py` (Unlicense) was read for the endpoints, the
//! privacy-guest filter and the metadata fields. Verified live on 2026-12-15 with yt-dlp's test clip
//! `jTBFnLKdLy15K`: the API answered with the title, 13 s, poster and tags; the MP4 redirected to
//! the CDN and answered 206. The HLS and social-video fallbacks were not exercised.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};

pub const NAME: &str = "medal";

pub fn matches(host: &str) -> bool {
    matches!(host, "medal.tv" | "www.medal.tv")
}

/// The clip id from `medal.tv/games/<game>/clips/<id>`.
fn clip_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        ["games", game, "clips", id] if !game.is_empty() && !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') => Some(id.to_string()),
        _ => None,
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = clip_id(url).ok_or("Unsupported Medal link: expected medal.tv/games/<game>/clips/<id>")?;
    let v = http.get_json(&format!("https://medal.tv/api/content/{id}"), &[("Accept", "application/json")])?;
    // Guest-only links carry this marker; they are not downloadable without an account.
    let text = |k: &str| v[k].as_str().filter(|u| !u.contains("video/privacy-protected-guest")).map(str::to_string);

    let mut formats: Vec<Format> = Vec::new();
    if let Some(src) = text("contentUrl") {
        let mut f = file_format("source", &src, "mp4");
        f.height = v["sourceHeight"].as_u64().map(|h| h as u32);
        formats.push(f);
    } else if let Some(m3u8) = text("contentUrlHls") {
        formats.push(hls_format(&m3u8));
    }
    if formats.is_empty() {
        // The API omits formats for some clips; this URL redirects to the file without login.
        let s = http.open(&format!("https://medal.tv/api/content/{id}/socialVideoUrl"), &[], Some((0, Some(0))))?;
        if s.status >= 400 {
            return Err("This Medal clip has no downloadable video".into());
        }
        formats.push(file_format("social", &s.final_url, "mp4"));
    }

    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: text("contentTitle").unwrap_or_else(|| format!("Medal {id}")),
        uploader: v["poster"]["displayName"].as_str().map(str::to_string),
        duration: v["videoLengthSeconds"].as_f64().map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: text("thumbnailUrl"),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::clip_id;

    #[test]
    fn links() {
        assert_eq!(clip_id("https://medal.tv/games/valorant/clips/jTBFnLKdLy15K").as_deref(), Some("jTBFnLKdLy15K"));
        assert_eq!(clip_id("https://medal.tv/games/cod-cold-war/clips/2um24TWdty0NA?x=1").as_deref(), Some("2um24TWdty0NA"));
        assert_eq!(clip_id("https://medal.tv/users/19335460"), None);
        assert_eq!(clip_id("https://medal.tv/games/valorant/clips/"), None);
    }
}
