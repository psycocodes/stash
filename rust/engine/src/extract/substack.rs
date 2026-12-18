//! Substack posts with a video or podcast audio (`<pub>.substack.com/p/<slug>`). Custom domains are
//! not matched. The post's public JSON (`/api/v1/posts/<slug>` on the publication's host) gives the
//! title, cover, duration and media. A podcast post's `podcast_url` is a stable
//! `api.substack.com` audio link that redirects to a signed CDN file. A video post's HLS stream is
//! `/api/v1/video/upload/<id>/src?type=hls` on the publication's host. Any post whose `audience` is
//! not `everyone` is refused before media is requested; a 401/403 on the media is also read as paid.
//!
//! Independent implementation; yt-dlp's `substack.py` (Unlicense) was read for the endpoints and
//! field names. Verified live on 2026-12-15: `persuasion1.substack.com/p/summers` (podcast,
//! `audience: everyone`, `podcast_duration` 4129.097; the audio link answered 307 to a
//! substackcdn `transcoded.mp3`) and `haleynahman.substack.com/p/i-made-a-vlog` (video,
//! `videoUpload.state` `transcoded`, `duration` 1737.303; the HLS URL answered 200 with an
//! `#EXTM3U` media playlist of `.ts` segments, and `type=mp4` answered 307 to `transcoded.mp4`).
//! Only headers and the first bytes were fetched; no media was downloaded. `/api/v1/publication`
//! answered 403 "Not authorized", so the uploader comes from the post's bylines only. UNVERIFIED:
//! the `audience` value of a paid post (no public paid post was checked) and the 403 media path.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;

pub const NAME: &str = "substack";

const PAID: &str = "This Substack post is for paid subscribers only; anonymous readers get no media for it";

pub fn matches(host: &str) -> bool {
    host.strip_suffix(".substack.com").is_some_and(|p| !p.is_empty() && !p.contains('.') && !matches!(p, "www" | "api"))
}

/// The publication subdomain and post slug from `<pub>.substack.com/p/<slug>`.
fn post_ref(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches(&host) {
        return None;
    }
    let publication = host.strip_suffix(".substack.com")?.to_string();
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        ["p", slug] if !slug.is_empty() && slug.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') => {
            Some((publication, (*slug).to_string()))
        }
        _ => None,
    }
}

/// Stream status check without reading the body. Anonymous refusals of media mean a paid post.
fn check_media(http: &Http, url: &str) -> Result<String, String> {
    let s = http.open(url, &[], Some((0, Some(0))))?;
    match s.status {
        401 | 403 => Err(PAID.into()),
        200..=299 => Ok(s.final_url),
        code => Err(format!("Substack answered HTTP {code} for this post's media")),
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (publication, slug) = post_ref(url).ok_or("Unsupported Substack link: expected <publication>.substack.com/p/<slug>")?;
    let base = format!("https://{publication}.substack.com");
    let page = http.get(&format!("{base}/api/v1/posts/{slug}"), &[("Accept", "application/json")])?;
    match page.status {
        200 => {}
        404 => return Err("This Substack post was not found".into()),
        403 => return Err("Substack refused this post (HTTP 403); it may be for paid subscribers only".into()),
        s => return Err(format!("Substack answered HTTP {s} for this post")),
    }
    let post: Value = serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON from Substack: {e}"))?;
    if post["audience"].as_str().is_some_and(|a| a != "everyone") {
        return Err(PAID.into());
    }

    let (duration, format) = if let Some(audio) = post["podcast_url"].as_str().filter(|s| s.starts_with("https://api.substack.com/")) {
        let final_url = check_media(http, audio)?;
        let ext = ytdlp_utils::determine_ext(&final_url, "mp3");
        (post["podcast_duration"].as_f64(), file_format("audio", audio, &ext.to_ascii_lowercase()))
    } else if let Some(id) = post["video_upload_id"].as_str().filter(|s| !s.is_empty()) {
        // The id goes into a URL, so accept only the UUID shape.
        if !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            return Err("This Substack post has an unexpected video id".into());
        }
        if post["videoUpload"]["state"].as_str().is_some_and(|s| s != "transcoded") {
            return Err("This Substack video is still processing; try again later".into());
        }
        let hls = format!("{base}/api/v1/video/upload/{id}/src?type=hls");
        check_media(http, &hls)?;
        (post["videoUpload"]["duration"].as_f64(), hls_format(&hls))
    } else {
        return Err("This Substack post has no video or podcast audio".into());
    };

    Ok(Extracted::Media(Media {
        id: post["id"].as_u64().map(|n| n.to_string()).unwrap_or(slug),
        title: post["title"].as_str().map(str::trim).filter(|s| !s.is_empty()).unwrap_or("Substack post").to_string(),
        uploader: post["publishedBylines"][0]["name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string),
        duration: duration.filter(|d| *d > 0.0).map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: post["cover_image"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{matches, post_ref};

    #[test]
    fn hosts() {
        assert!(matches("persuasion1.substack.com"));
        assert!(matches("haleynahman.substack.com"));
        assert!(!matches("substack.com"));
        assert!(!matches("www.substack.com"));
        assert!(!matches("api.substack.com"));
        assert!(!matches("a.b.substack.com"));
        assert!(!matches("www.persuasion.community"));
        assert!(!matches("substack.com.example.net"));
    }

    #[test]
    fn post_refs() {
        assert_eq!(post_ref("https://persuasion1.substack.com/p/summers"), Some(("persuasion1".into(), "summers".into())));
        assert_eq!(post_ref("https://haleynahman.substack.com/p/i-made-a-vlog?s=r"), Some(("haleynahman".into(), "i-made-a-vlog".into())));
        assert_eq!(post_ref("https://haleynahman.substack.com/p/-dear-danny-i-found"), Some(("haleynahman".into(), "-dear-danny-i-found".into())));
        assert_eq!(post_ref("https://haleynahman.substack.com/podcast"), None);
        assert_eq!(post_ref("https://haleynahman.substack.com/p/"), None);
        assert_eq!(post_ref("https://haleynahman.substack.com/p/a/b"), None);
        assert_eq!(post_ref("https://www.persuasion.community/p/summers"), None);
    }
}
