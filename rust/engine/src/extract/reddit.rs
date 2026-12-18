//! Reddit video posts (v.redd.it) without the JSON API, which answers "403 Blocked" to
//! non-browser clients (yt-dlp needs TLS impersonation for it). The post's embed page
//! (embed.reddit.com) carries the HLS master with its separate audio, and oEmbed carries the
//! title and author. Short links (redd.it, v.redd.it, /comments/<id>) are resolved by
//! following Reddit's redirects to the full post path, which the embed page needs.
//!
//! Independent implementation; yt-dlp's `reddit.py` (Unlicense) was read for the URL shapes.
//! Verified live on 2026-12-15.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;

pub const NAME: &str = "reddit";

pub fn matches(host: &str) -> bool {
    host == "redd.it" || host == "v.redd.it" || host == "reddit.com" || host.ends_with(".reddit.com")
}

/// `(subreddit-or-user path prefix, post id)` from a full post path such as
/// `/r/aww/comments/90bu6w/title/` or `/user/x/comments/nip71r/...`.
fn post_path(path: &str) -> Option<(String, String)> {
    let c = Regex::new(r"^/((?:r|u|user)/[^/]+)/comments/([a-z0-9]+)").unwrap().captures(path)?;
    Some((c[1].to_string(), c[2].to_string()))
}

fn oembed(http: &Http, post: &str) -> Option<serde_json::Value> {
    let q: String = url::form_urlencoded::byte_serialize(post.as_bytes()).collect();
    http.get_json(&format!("https://www.reddit.com/oembed?url={q}"), &[]).ok()
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let u = url::Url::parse(url).map_err(|e| e.to_string())?;
    let (prefix, id) = match post_path(u.path()) {
        Some(p) => p,
        None => {
            let bare = Regex::new(r"^/(?:comments/)?([a-z0-9]{5,10})/?$").unwrap().captures(u.path()).map(|c| c[1].to_string());
            match bare.filter(|_| u.host_str() != Some("v.redd.it")) {
                // redd.it/<id> and reddit.com/comments/<id>: oEmbed accepts any subreddit and links the real one.
                Some(id) => {
                    let o = oembed(http, &format!("https://www.reddit.com/r/x/comments/{id}/")).ok_or("Reddit has no post with this id")?;
                    let href = Regex::new(r#"href="https://www\.reddit\.com(/[^"]+)""#).unwrap().captures(o["html"].as_str().unwrap_or("")).map(|c| c[1].to_string());
                    href.as_deref().and_then(post_path).ok_or("Reddit did not say where this post lives")?
                }
                // v.redd.it/<id>, reddit.com/video/<id>: the redirect target is the post (only its URL is used).
                None => {
                    let s = http.open(url, &[], Some((0, Some(0))))?;
                    let f = url::Url::parse(&s.final_url).map_err(|e| e.to_string())?;
                    post_path(f.path()).ok_or("Unsupported Reddit link: expected a post (…/comments/<id>/…)")?
                }
            }
        }
    };
    let permalink = format!("https://www.reddit.com/{prefix}/comments/{id}/");
    let page = http.get(&format!("https://embed.reddit.com/{prefix}/comments/{id}/"), &[])?;
    if page.status >= 400 {
        return Err(format!("Reddit answered HTTP {} for this post (removed, private or quarantined?)", page.status));
    }
    let hls = Regex::new(r#"https://v\.redd\.it/[a-z0-9]+/HLSPlaylist\.m3u8[^"'\s]*"#)
        .unwrap()
        .find(&page.body)
        .map(|m| ytdlp_utils::unescape_html(m.as_str()))
        .ok_or("This Reddit post has no Reddit-hosted video (image, text or external link posts are not supported yet)")?;
    let oembed = oembed(http, &permalink);
    let field = |k: &str| oembed.as_ref().and_then(|o| o[k].as_str()).map(ytdlp_utils::unescape_html).filter(|s| !s.is_empty());
    let duration = Regex::new(r#"&quot;duration&quot;:(\d+)"#).unwrap().captures(&page.body).and_then(|c| c[1].parse().ok());
    Ok(Extracted::Media(Media {
        title: field("title").unwrap_or_else(|| format!("Reddit video {id}")),
        id,
        uploader: field("author_name"),
        duration,
        extractor: NAME.into(),
        webpage_url: permalink,
        thumbnail: None,
        formats: vec![hls_format(&hls)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn paths() {
        assert_eq!(super::post_path("/r/aww/comments/90bu6w/heat_index/"), Some(("r/aww".into(), "90bu6w".into())));
        assert_eq!(super::post_path("/user/creepyt0es/comments/nip71r/x/"), Some(("user/creepyt0es".into(), "nip71r".into())));
        assert_eq!(super::post_path("/comments/124pp33"), None);
    }
}
