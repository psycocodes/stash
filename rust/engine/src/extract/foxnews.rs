//! Fox News and Fox Business videos: `video.foxnews.com/v/<id>`, `www.foxnews.com/video/<id>`,
//! `video.foxbusiness.com/v/<id>` and the `video-embed.html?video_id=<id>` player links.
//!
//! The video's public AMP feed (`api.foxnews.com/v3/video-player/<id>`) names the title, duration,
//! the Brightcove HLS master (unencrypted, adaptive) and a WebVTT caption file. Other pages on
//! these hosts (articles, shows) go to generic discovery.
//!
//! Independent implementation; yt-dlp's `foxnews.py` (Unlicense) was read for the feed endpoint.

use super::amp;
use crate::http::Http;
use crate::model::{Extracted, Options};

pub const NAME: &str = "foxnews";

pub fn matches(host: &str) -> bool {
    matches!(
        host,
        "foxnews.com" | "www.foxnews.com" | "video.foxnews.com" | "video.insider.foxnews.com" | "insider.foxnews.com" | "video.foxbusiness.com"
    )
}

/// The numeric video id of a Fox video link.
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let digits = |s: &str| (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.to_string());
    if let Some((_, v)) = u.query_pairs().find(|(k, _)| k == "video_id") {
        return digits(&v);
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        ["v", id, ..] | ["video", id] => digits(id),
        _ => None,
    }
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let Some(id) = video_id(url) else {
        // Depth 2: plain media discovery only, so a page whose embed points back here cannot loop.
        return super::generic::extract(http, url, opts, 2);
    };
    let page = http.get(&format!("https://api.foxnews.com/v3/video-player/{id}?callback=uid_{id}"), &[])?;
    if page.status >= 400 {
        return Err(format!("Fox News returned HTTP {} for this video", page.status));
    }
    let mut m = amp::media(&page.body, NAME, url).map_err(|e| format!("Fox News: {e}"))?;
    m.id = id;
    Ok(Extracted::Media(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_and_ids() {
        assert!(matches("video.foxnews.com") && matches("www.foxnews.com") && matches("video.foxbusiness.com"));
        assert!(!matches("foxnews.example.com"));
        assert_eq!(video_id("https://video.foxnews.com/v/6320653836112").as_deref(), Some("6320653836112"));
        assert_eq!(video_id("http://video.foxnews.com/v/3937480/frozen-in-time/#sp=show-clips").as_deref(), Some("3937480"));
        assert_eq!(video_id("https://www.foxnews.com/video/6328632286112").as_deref(), Some("6328632286112"));
        assert_eq!(video_id("http://video.foxnews.com/v/video-embed.html?video_id=3937480&d=video.foxnews.com").as_deref(), Some("3937480"));
        assert_eq!(video_id("https://www.foxnews.com/politics/some-article"), None);
        assert_eq!(video_id("https://video.foxnews.com/v/abc"), None);
    }
}
