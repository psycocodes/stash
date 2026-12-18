//! ESPN video clips (`espn.com/video/clip/_/id/<id>`, `espn.com/video/clip?id=<id>`,
//! `espn.com/video/iframe/twitter/?id=<id>`, `espn.com/<section>/video/<id>/<slug>`).
//!
//! The public clip API (`api-app.espn.com/v1/video/clips/<id>`) answers without sign-in with
//! `links.source`: a progressive MP4 (`href`, also under `HD`, `full`, `mezzanine`) and an HLS
//! playlist (`HLS.href`). The `links.mobile` / `streaming` entries point at an authenticated
//! `watch.auth.api.espn.com` endpoint and are ignored. Other ESPN pages go to generic discovery.
//!
//! Independent implementation; yt-dlp's `espn.py` (Unlicense) was read for the URL shapes. The
//! API's link layout changed since: links are now `{ "href": … }` objects, not bare strings.

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use serde_json::Value;
use ytdlp_utils::clean_html;

pub const NAME: &str = "espn";

pub fn matches(host: &str) -> bool {
    ["espn.com", "espn.go.com", "espn.in", "espn.co.uk", "espn.com.au", "espn.com.br"]
        .iter()
        .any(|d| host.strip_suffix(d).is_some_and(|p| p.is_empty() || p.ends_with('.')))
}

fn digits(s: &str) -> Option<&str> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then_some(s)
}

/// The clip id when the link is an ESPN video page.
fn clip_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let query_id = || u.query_pairs().find(|(k, _)| k == "id").and_then(|(_, v)| digits(&v).map(str::to_string));
    match segs.as_slice() {
        ["video", "clip" | "iframe", rest @ ..] => match rest {
            ["_", "id", id, ..] => digits(id).map(str::to_string),
            _ => query_id(),
        },
        [_, "video", id, ..] => digits(id).map(str::to_string),
        _ => None,
    }
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let Some(id) = clip_id(url) else {
        // Depth 2: plain media discovery only, so a page whose embed points back here cannot loop.
        return super::generic::extract(http, url, opts, 2);
    };
    let page = http.get(&format!("https://api-app.espn.com/v1/video/clips/{id}"), &[])?;
    if page.status == 404 {
        return Err("ESPN has no video with this id (clips expire after a few days)".into());
    }
    if page.status >= 400 {
        return Err(format!("ESPN returned HTTP {} for this clip", page.status));
    }
    let json: Value = serde_json::from_str(&page.body).map_err(|e| format!("ESPN sent an unreadable clip description: {e}"))?;
    from_clip(&json, &id, url)
}

fn href(v: &Value) -> Option<&str> {
    v["href"].as_str().filter(|u| u.starts_with("https://"))
}

fn from_clip(json: &Value, id: &str, url: &str) -> Result<Extracted, String> {
    let c = json["videos"].as_array().and_then(|v| v.first()).ok_or("ESPN returned no video for this id")?;
    let source = &c["links"]["source"];
    let mut formats: Vec<Format> = Vec::new();
    // The MP4 sits under several keys with the same URL; keep the first of each.
    for u in [href(source), href(&source["HD"]), href(&source["full"]), href(&source["mezzanine"])].into_iter().flatten() {
        if !formats.iter().any(|f| f.url == u) {
            let mp4 = u.split(['?', '#']).next().unwrap_or(u).ends_with(".mp4");
            formats.push(if mp4 { file_format("mp4", u, "mp4") } else { hls_format(u) });
        }
    }
    if let Some(u) = href(&source["HLS"]) {
        formats.push(hls_format(u));
    }
    if formats.is_empty() {
        return Err("This ESPN clip has no playable stream".into());
    }
    let title = ["headline", "title", "caption"].iter().find_map(|k| c[k].as_str().map(str::trim).filter(|s| !s.is_empty())).map(clean_html);
    Ok(Extracted::Media(Media {
        id: id.into(),
        title: title.unwrap_or_else(|| format!("ESPN video {id}")),
        uploader: None,
        duration: c["duration"].as_f64().filter(|&d| d > 0.0).map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: c["thumbnail"].as_str().filter(|u| u.starts_with("https://")).map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;

    const CLIP: &str = r#"{"resultsCount":1,"videos":[{"id":50786409,"headline":"DK Metcalf &amp; Travis Hunter get chippy","duration":17,
        "thumbnail":"https://espnmedia-cdn.akamaized.net/t.jpg",
        "links":{"mobile":{"href":"https://watch.auth.api.espn.com/video/auth/brightcove/x/asset"},
          "source":{"href":"https://espnmedia-cdn.akamaized.net/a/b.mp4","HD":{"href":"https://espnmedia-cdn.akamaized.net/a/b.mp4"},
            "HLS":{"href":"https://cmp-espn.media.dssott.com/opp/hls/a/playlist.m3u8","9x16":{"href":"https://x/9x16.m3u8"}},
            "mezzanine":{"href":"https://espnmedia-cdn.akamaized.net/a/b.mp4"}}}}]}"#;

    #[test]
    fn hosts_and_ids() {
        assert!(
            matches("www.espn.com")
                && matches("espn.go.com")
                && matches("broadband.espn.go.com")
                && matches("www.espn.in")
                && !matches("notespn.com")
        );
        for (u, id) in [
            ("http://espn.go.com/video/clip?id=10365079", Some("10365079")),
            ("https://www.espn.com/video/clip/_/id/50786409/dk-metcalf", Some("50786409")),
            ("https://cdn.espn.go.com/video/clip/_/id/19771774", Some("19771774")),
            ("https://espn.go.com/video/iframe/twitter/?cms=espn&id=10365079", Some("10365079")),
            ("http://www.espn.com/espnw/video/26066627/arkansas-gibson", Some("26066627")),
            ("https://www.espn.com/nfl/story/_/id/123/x", None),
            ("https://www.espn.com/video/", None),
        ] {
            assert_eq!(clip_id(u).as_deref(), id, "{u}");
        }
    }

    #[test]
    fn clip_formats() {
        let json: Value = serde_json::from_str(CLIP).unwrap();
        let Extracted::Media(m) = from_clip(&json, "50786409", "https://www.espn.com/video/clip/_/id/50786409").unwrap() else { panic!() };
        assert_eq!((m.duration, m.title.as_str()), (Some(17), "DK Metcalf & Travis Hunter get chippy"));
        let kinds: Vec<_> = m.formats.iter().map(|f| (f.protocol, f.url.rsplit('/').next().unwrap().to_string())).collect();
        assert_eq!(kinds, [(Protocol::Https, "b.mp4".into()), (Protocol::Hls, "playlist.m3u8".into())]);
    }

    #[test]
    fn clip_without_streams() {
        let json: Value = serde_json::from_str(r#"{"videos":[{"id":1,"links":{"mobile":{"href":"https://watch.auth.api.espn.com/x"}}}]}"#).unwrap();
        assert!(from_clip(&json, "1", "u").is_err());
        assert!(from_clip(&serde_json::json!({"videos": []}), "1", "u").is_err());
    }
}
