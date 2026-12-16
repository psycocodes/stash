//! ABC News videos: `abcnews.go.com/.../video/<slug>-<id>`, `abcnews.com/video/<id>` (where the old
//! links now land), and `video/embed?id=<id>` players.
//!
//! The video's public AMP item feed (`abcnews.go.com/video/itemfeed?id=<id>`) names the title,
//! duration, an HLS playlist (adaptive, unencrypted) and a progressive MP4. Its caption track is a
//! transcript in an unverified format and is not offered. Story pages (`.../story?id=`) and other
//! pages go to generic discovery.
//!
//! Independent implementation; yt-dlp's `abcnews.py` (Unlicense) was read for the feed endpoint.

use super::amp;
use crate::hls;
use crate::http::Http;
use crate::model::{Extracted, Options, Protocol};

pub const NAME: &str = "abcnews";

pub fn matches(host: &str) -> bool {
    matches!(host, "abcnews.go.com" | "abcnews.com" | "www.abcnews.com" | "fivethirtyeight.abcnews.go.com")
}

fn digits(s: &str) -> Option<&str> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then_some(s)
}

/// The numeric video id of an ABC News video link.
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    if let Some((_, v)) = u.query_pairs().find(|(k, _)| k == "id") {
        let is_player = u.path_segments()?.any(|s| matches!(s, "embed" | "itemfeed"));
        return is_player.then(|| digits(&v).map(str::to_string)).flatten();
    }
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let i = segs.iter().position(|s| *s == "video")?;
    match segs.get(i + 1..)? {
        // abcnews.com/video/<id>/ and fivethirtyeight.abcnews.go.com/video/embed/<n>/<id>
        [id] | [_, id] if digits(id).is_some() => Some(id.to_string()),
        [_, _, id] if segs[i + 1] == "embed" => digits(id).map(str::to_string),
        // .../video/<slug>-<id>
        [slug] => digits(slug.rsplit('-').next()?).map(str::to_string),
        _ => None,
    }
}

/// Some older AMP feeds say exactly three minutes for every rendition (e.g.
/// 20411932, actually 1096 s). Only replace that value for a complete VOD.
fn vod_duration(text: &str) -> Option<u64> {
    let mut seconds = 0.0;
    let mut pending = None;
    let mut ended = false;
    for line in text.lines().map(str::trim) {
        if let Some(inf) = line.strip_prefix("#EXTINF:") {
            let d = inf.split(',').next()?.trim().parse::<f64>().ok()?;
            if pending.is_some() || !d.is_finite() || d <= 0.0 {
                return None;
            }
            pending = Some(d);
        } else if line == "#EXT-X-ENDLIST" {
            ended = true;
        } else if !line.is_empty() && !line.starts_with('#') {
            seconds += pending.take()?;
        }
    }
    (ended && pending.is_none() && seconds >= 0.5 && seconds < u64::MAX as f64).then(|| seconds.round() as u64)
}

fn check_duration(http: &Http, url: &str, opts: &Options) -> Option<u64> {
    let mut page = http.get(url, &[]).ok()?;
    if page.status != 200 {
        return None;
    }
    if hls::is_master(&page.body) {
        let variants = hls::try_parse_master(&page.body, &page.final_url).ok()?;
        let variant = hls::pick_variant(&variants, opts.max_height)?;
        page = http.get(&variant.url, &[]).ok()?;
    }
    if page.status != 200 {
        return None;
    }
    vod_duration(&page.body)
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let Some(id) = video_id(url) else {
        // Depth 2: plain media discovery only, so a page whose embed points back here cannot loop.
        return super::generic::extract(http, url, opts, 2);
    };
    let page = http.get(&format!("https://abcnews.go.com/video/itemfeed?id={id}"), &[])?;
    if page.status >= 400 {
        return Err(format!("ABC News returned HTTP {} for this video", page.status));
    }
    let mut m = amp::media(&page.body, NAME, url).map_err(|e| format!("ABC News: {e}"))?;
    if m.duration == Some(180)
        && let Some(f) = m.formats.iter().find(|f| f.protocol == Protocol::Hls)
        && let Some(seconds) = check_duration(http, &f.url, opts)
    {
        m.duration = Some(seconds);
    }
    m.id = id;
    Ok(Extracted::Media(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_complete_playlists_override_feed_duration() {
        let video = "#EXTM3U\n#EXTINF:6.4,\na.ts\n#EXTINF:3.4,\nb.ts\n";
        assert_eq!(vod_duration(&format!("{video}#EXT-X-ENDLIST")), Some(10));
        assert_eq!(vod_duration(video), None);
        for bad in ["c.ts", "#EXTINF:5,", "#EXTINF:NaN,\nc.ts", "#EXTINF:-1,\nc.ts"] {
            assert_eq!(vod_duration(&format!("{video}{bad}\n#EXT-X-ENDLIST")), None);
        }
    }

    #[test]
    fn hosts_and_ids() {
        assert!(matches("abcnews.go.com") && matches("abcnews.com") && !matches("go.com"));
        let id = |u: &str| video_id(u).unwrap_or_default();
        assert_eq!(id("http://abcnews.go.com/ThisWeek/video/week-exclusive-irans-foreign-minister-zarif-20411932"), "20411932");
        assert_eq!(id("https://abcnews.go.com/GMA/News/video/history-christmas-story-67894761"), "67894761");
        assert_eq!(id("https://abcnews.com/video/20411932/"), "20411932");
        assert_eq!(id("http://abcnews.go.com/video/embed?id=46979033"), "46979033");
        assert_eq!(id("http://abcnews.go.com/video/itemfeed?id=46979033"), "46979033");
        assert_eq!(id("http://fivethirtyeight.abcnews.go.com/video/embed/56519087/56519109"), "56519109");
        assert_eq!(video_id("https://abcnews.go.com/Politics/some-story/story?id=51286501"), None);
        assert_eq!(video_id("https://abcnews.go.com/video"), None);
        assert_eq!(video_id("https://abcnews.go.com/Politics/article-without-id"), None);
    }
}
