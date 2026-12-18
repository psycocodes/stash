//! Tumblr posts with a native video (`<blog>.tumblr.com/post/<id>` and `tumblr.com/<blog>/<id>`):
//! the MP4 of the post's `tumblr` video block, read from the page's `___INITIAL_STATE___` JSON.
//! The subdomain page has no such block, so it falls back to the Open Graph video, and only when
//! that is an MP4. Videos embedded from other hosts (Dailymotion, YouTube, …) fail with a message
//! naming the host. Login, dashboard-only posts and the HD/SD iframe variant are not handled.
//!
//! Independent implementation; yt-dlp's `tumblr.py` (Unlicense) was read for the link shapes and
//! for the WhatsApp user agent that gets the public post. Verified live on 2026-12-15 with
//! `anyaboz/765332564457209856` in both URL forms: the state block carried the 1080x1920 MP4, which
//! answered 206 video/mp4 for a 1-byte range. yt-dlp's oracle run failed that day (connection dropped).

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "tumblr";

/// The public post comes back to this user agent, as in yt-dlp.
const UA: &str = "WhatsApp/2.0";

static STATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<script type="application/json" id="___INITIAL_STATE___">(.*?)</script>"#).unwrap());

pub fn matches(host: &str) -> bool {
    host == "tumblr.com" || host == "www.tumblr.com" || host.ends_with(".tumblr.com")
}

/// Blog name and post id from `<blog>.tumblr.com/post/<id>[/slug]` or `tumblr.com/<blog>/<id>[/slug]`.
pub fn post_ref(url: &str) -> Option<(String, String)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let is_id = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if host == "tumblr.com" || host == "www.tumblr.com" {
        match segs.as_slice() {
            [blog, id, ..] if is_id(id) => Some(((*blog).to_string(), (*id).to_string())),
            _ => None,
        }
    } else {
        let blog = host.strip_suffix(".tumblr.com")?;
        match segs.as_slice() {
            ["post", id, ..] if is_id(id) => Some((blog.to_string(), (*id).to_string())),
            _ => None,
        }
    }
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let re = Regex::new(&format!(r#"\s{name}="([^"]*)""#)).ok()?;
    Some(ytdlp_utils::unescape_html(&re.captures(tag)?[1]))
}

fn meta(html: &str, prop: &str) -> Option<String> {
    let re = Regex::new(&format!(r#"<meta\s[^>]*property="{prop}"[^>]*>"#)).ok()?;
    attr(re.find(html)?.as_str(), "content")
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (blog, id) = post_ref(url).ok_or("Unsupported Tumblr link: expected a post (<blog>.tumblr.com/post/<id> or tumblr.com/<blog>/<id>)")?;
    let page = http.get(&format!("https://www.tumblr.com/{blog}/{id}"), &[("User-Agent", UA)])?;
    if page.status >= 400 {
        return Err(format!("Tumblr says: HTTP {} for this post", page.status));
    }
    let state: Option<Value> = STATE.captures(&page.body).and_then(|c| serde_json::from_str(&c[1]).ok());
    let post = state.as_ref().map(|s| &s["PeeprRoute"]["initialTimeline"]["objects"][0]);
    let blocks: Vec<&Value> = post
        .and_then(|p| p["content"].as_array())
        .map(|a| a.iter().filter(|b| b["type"] == "video").collect())
        .unwrap_or_default();
    let native = blocks.iter().find(|b| b["provider"] == "tumblr").copied();
    let src = match (native, blocks.first()) {
        (Some(b), _) => b["media"]["url"].as_str().map(str::to_string),
        (None, Some(b)) => {
            return Err(format!("This Tumblr post embeds a {} video; open it on that site", b["provider"].as_str().unwrap_or("third-party")));
        }
        (None, None) => meta(&page.body, "og:video").filter(|u| u.ends_with(".mp4")),
    };
    let src = src.ok_or("No video could be found in this Tumblr post (it may be a text post, or need a login)")?;
    let mut format = file_format("original", &src, "mp4");
    format.height = native.and_then(|b| b["media"]["height"].as_u64()).map(|h| h as u32);
    Ok(Extracted::Media(Media {
        id,
        title: post.and_then(|p| p["summary"].as_str()).filter(|s| !s.is_empty()).map(str::to_string).or_else(|| meta(&page.body, "og:title")).unwrap_or_else(|| blog.clone()),
        uploader: post.and_then(|p| p["blogName"].as_str()).map(str::to_string).or(Some(blog)),
        duration: native.and_then(|b| b["duration"].as_u64()).map(|ms| (ms + 500) / 1000), // the post data counts milliseconds
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: native.and_then(|b| b.pointer("/poster/0/url")).and_then(Value::as_str).map(str::to_string).or_else(|| meta(&page.body, "og:image")),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::post_ref;

    #[test]
    fn refs() {
        assert_eq!(post_ref("https://anyaboz.tumblr.com/post/765332564457209856/my-music-video").unwrap(), ("anyaboz".to_string(), "765332564457209856".to_string()));
        assert_eq!(post_ref("https://www.tumblr.com/anyaboz/765332564457209856?source=share").unwrap(), ("anyaboz".to_string(), "765332564457209856".to_string()));
        assert_eq!(post_ref("https://www.tumblr.com/anyaboz"), None);
        assert_eq!(post_ref("https://anyaboz.tumblr.com/archive"), None);
    }
}
