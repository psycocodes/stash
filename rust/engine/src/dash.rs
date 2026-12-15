//! DASH manifests whose representations are single files (`<BaseURL>` per representation, the
//! "on-demand" profile Instagram and Facebook use). Each representation becomes a plain HTTPS
//! format; manifests built from segment templates or lists are not handled here and their
//! representations are skipped.

use crate::model::{Format, Protocol};
use regex::Regex;

fn attr(tag: &str, key: &str) -> Option<String> {
    Regex::new(&format!(r#"\s{key}="([^"]*)""#)).unwrap().captures(tag).map(|c| ytdlp_utils::unescape_html(&c[1]))
}

/// Formats for every BaseURL representation in `mpd` (relative URLs resolved against `base`).
pub fn base_url_formats(mpd: &str, base: &str) -> Vec<Format> {
    let set_re = Regex::new(r"(?s)<AdaptationSet\b([^>]*)>(.*?)</AdaptationSet>").unwrap();
    let rep_re = Regex::new(r"(?s)<Representation\b([^>]*?)(?:/>|>(.*?)</Representation>)").unwrap();
    let url_re = Regex::new(r"(?s)<BaseURL[^>]*>(.*?)</BaseURL>").unwrap();
    let mut out = Vec::new();
    for set in set_re.captures_iter(mpd) {
        let (set_attrs, body) = (&set[1], &set[2]);
        for rep in rep_re.captures_iter(body) {
            let (a, inner) = (&rep[1], rep.get(2).map_or("", |m| m.as_str()));
            let Some(u) = url_re.captures(inner) else { continue };
            let url = crate::hls::resolve(base, ytdlp_utils::unescape_html(u[1].trim()).as_str());
            let get = |k: &str| attr(a, k).or_else(|| attr(set_attrs, k));
            let mime = get("mimeType").unwrap_or_default();
            let content = get("contentType").unwrap_or_default();
            let codecs = get("codecs");
            let audio = mime.starts_with("audio") || content == "audio";
            let video = mime.starts_with("video") || content == "video";
            if !audio && !video {
                continue;
            }
            let num = |k: &str| get(k).and_then(|v| v.parse::<u64>().ok());
            out.push(Format {
                id: format!("dash-{}", get("id").unwrap_or_else(|| out.len().to_string())),
                url,
                protocol: Protocol::Https,
                ext: if audio { "m4a".into() } else if mime.contains("webm") { "webm".into() } else { "mp4".into() },
                vcodec: video.then(|| codecs.clone().unwrap_or_else(|| "unknown".into())),
                acodec: audio.then(|| codecs.clone().unwrap_or_else(|| "unknown".into())),
                height: num("height").map(|h| h as u32),
                fps: get("frameRate").and_then(|f| f.split('/').next().and_then(|n| n.parse().ok())),
                bitrate: num("bandwidth"),
                filesize: num("FBContentLength"),
                language: None,
                preferred: true,
                headers: vec![],
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn base_urls() {
        let mpd = r#"<MPD><Period><AdaptationSet id="0" maxHeight="1280"><Representation id="1v" mimeType="video/mp4" codecs="avc1.64001F" width="720" height="1280" frameRate="30" bandwidth="3140618" FBContentLength="1949801"><BaseURL>https://cdn/v.mp4?a=1&amp;b=2</BaseURL><SegmentBase indexRange="0-1"/></Representation></AdaptationSet>
            <AdaptationSet contentType="audio"><Representation id="2a" mimeType="audio/mp4" codecs="mp4a.40.5" bandwidth="64000"><BaseURL>a.mp4</BaseURL></Representation><Representation id="3" mimeType="audio/mp4"><SegmentTemplate media="x"/></Representation></AdaptationSet></Period></MPD>"#;
        let f = super::base_url_formats(mpd, "https://cdn/dir/m.mpd");
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].url.as_str(), f[0].height, f[0].fps, f[0].filesize), ("https://cdn/v.mp4?a=1&b=2", Some(1280), Some(30), Some(1949801)));
        assert_eq!((f[0].vcodec.as_deref(), f[0].acodec.as_deref()), (Some("avc1.64001F"), None));
        assert_eq!((f[1].url.as_str(), f[1].ext.as_str(), f[1].acodec.as_deref(), f[1].vcodec.as_deref()), ("https://cdn/dir/a.mp4", "m4a", Some("mp4a.40.5"), None));
    }
}
