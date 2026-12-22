//! Coub clips (`coub.com/view/<id>` and `coub.com/embed/<id>`). The public JSON at
//! `coub.com/api/v2/coubs/<id>.json` lists one pass of the loop (muted) and its sound, usually minutes
//! longer, as separate HTML5 renditions, plus Coub's own file for sharing: the loop repeated with its
//! sound for 10 to 20 s. A video download takes that file; joining the other two, as yt-dlp does, leaves
//! a still picture under minutes of sound. Music takes the whole audio track. The mobile and iPhone
//! copies are not listed. Remixes, private clips and unknown ids fail with Coub's message.
//!
//! Independent implementation; yt-dlp's `coub.py` (Unlicense) was read for the endpoint and the
//! rendition layout. Verified live on 2026-12-15 with yt-dlp's test clip `5u5n1`: the JSON gave the
//! title "The Matrix Moonwalk", 4.6 s, the channel and the HTML5 video and audio URLs; the high-quality
//! video answered 206 for one byte. yt-dlp listed the same renditions.

use super::file_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use serde_json::Value;

pub const NAME: &str = "coub";

pub fn matches(host: &str) -> bool {
    matches!(host, "coub.com" | "www.coub.com" | "c-cdn.coub.com")
}

/// The clip id from `coub.com/view/<id>` or `coub.com/embed/<id>`.
fn coub_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    // The old Flash player (`c-cdn.coub.com/fb-player.swf?coubID=<id>`) names the coub in its query.
    if u.path() == "/fb-player.swf" {
        return u.query_pairs().find(|(k, _)| k == "coubID").map(|(_, v)| v.into_owned()).filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()));
    }
    match u.path_segments()?.collect::<Vec<_>>().as_slice() {
        ["view" | "embed", id] if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()) => Some(id.to_string()),
        _ => None,
    }
}

fn num(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = coub_id(url).ok_or("Unsupported Coub link: expected coub.com/view/<id>")?;
    let c = http.get_json(&format!("https://coub.com/api/v2/coubs/{id}.json"), &[("Accept", "application/json")])?;
    media(id, &c).map(Extracted::Media)
}

fn media(id: String, c: &Value) -> Result<Media, String> {
    if let Some(e) = c["error"].as_str() {
        return Err(format!("Coub says: {e}"));
    }

    let shared = c["file_versions"]["share"]["default"].as_str().filter(|u| !u.is_empty());
    let mut formats: Vec<Format> = shared.map(|u| file_format("share", u, "mp4")).into_iter().collect();
    for kind in if shared.is_some() { &["audio"][..] } else { &["video", "audio"] } {
        for (quality, item) in c["file_versions"]["html5"][*kind].as_object().into_iter().flatten() {
            let Some(src) = item["url"].as_str() else { continue };
            // The high and med audio entries share one file; keep it once.
            if formats.iter().any(|f| f.url == src) {
                continue;
            }
            let mut f = file_format(&format!("html5-{kind}-{quality}"), src, &ytdlp_utils::determine_ext(src, "mp4"));
            f.filesize = num(&item["size"]);
            if *kind == "video" {
                f.acodec = None;
            } else {
                f.vcodec = None;
            }
            formats.push(f);
        }
    }
    if formats.is_empty() {
        return Err("This Coub clip has no downloadable renditions".into());
    }

    Ok(Media {
        id: id.clone(),
        title: c["title"].as_str().unwrap_or(&id).to_string(),
        uploader: c["channel"]["title"].as_str().map(str::to_string),
        duration: None, // Coub gives one pass of the loop, which is the length of neither file
        extractor: NAME.into(),
        webpage_url: format!("https://coub.com/view/{id}"),
        thumbnail: c["picture"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    })
}

#[cfg(test)]
mod tests {
    use super::{Value, coub_id, media};
    use serde_json::json;

    /// Trimmed from the live answer for `5u5n1` on 2026-12-22: a 4.6 s loop with 294 s of sound.
    #[test]
    fn the_shared_file_replaces_the_silent_loop() {
        let html5 = json!({"video": {"high": {"url": "https://a.coub.com/muted_big.mp4", "size": 1838688}},
            "audio": {"high": {"url": "https://a.coub.com/med.mp3", "size": 4706637}, "med": {"url": "https://a.coub.com/med.mp3", "size": 4706637}, "sample_duration": 8.057}});
        let mut c = json!({"title": "The Matrix Moonwalk", "duration": 4.6, "file_versions": {"html5": html5, "share": {"default": "https://a.coub.com/looped.mp4"}}});
        let tracks = |c: &Value| media("5u5n1".into(), c).unwrap().formats.into_iter().map(|f| (f.has_video(), f.has_audio(), f.url)).collect::<Vec<_>>();
        assert_eq!(tracks(&c), [(true, true, "https://a.coub.com/looped.mp4".into()), (false, true, "https://a.coub.com/med.mp3".to_string())]);
        assert_eq!(media("5u5n1".into(), &c).unwrap().duration, None);
        c["file_versions"]["share"] = json!({});
        assert_eq!(tracks(&c), [(true, false, "https://a.coub.com/muted_big.mp4".into()), (false, true, "https://a.coub.com/med.mp3".to_string())]);
    }

    #[test]
    fn links() {
        assert_eq!(coub_id("http://coub.com/view/5u5n1").as_deref(), Some("5u5n1"));
        assert_eq!(coub_id("https://coub.com/embed/237d5l5h?autostart=true").as_deref(), Some("237d5l5h"));
        assert_eq!(coub_id("https://coub.com/coubs/5u5n1"), None);
        assert_eq!(coub_id("https://coub.com/view/"), None);
        assert_eq!(coub_id("http://c-cdn.coub.com/fb-player.swf?bot_type=vk&coubID=7w5a4").as_deref(), Some("7w5a4"));
    }
}
