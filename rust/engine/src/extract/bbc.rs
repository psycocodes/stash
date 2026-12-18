//! BBC News videos and BBC programme or Sounds clips that play outside the UK:
//! `bbc.com/news/videos/<id>`, `bbc.com/news/articles/<id>` (articles with video clips),
//! `bbc.co.uk/programmes/<pid>`, `bbc.co.uk/sounds/play/<pid>`, `bbc.co.uk/music/clips/<pid>`.
//! BBC iPlayer links are not handled here (UK-only; left to a VPN check).
//!
//! A News page lists its clips in `__NEXT_DATA__` (`mediaMetadata` blocks with the version id); a
//! programme or Sounds pid is resolved through `programmes/<pid>/playlist.json`. The version id then
//! goes to BBC's public media selector (`open.live.bbc.co.uk/mediaselector/6/select/version/2.0`,
//! media set `iptv-all`, then `pc`), which names HLS streams (video up to 1080p, or audio) and TTML
//! captions. Items BBC restricts to the UK come back from the selector with a `notukerror`/`geolocation`
//! result and fail with a plain message; nothing here tries to get around that.
//!
//! Independent implementation; yt-dlp's `bbc.py` (Unlicense) was read for the selector and page layout.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Subtitle};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const NAME: &str = "bbc";

const SELECTOR: &str = "https://open.live.bbc.co.uk/mediaselector/6/select/version/2.0/mediaset";
// `iptv-all` serves the better HLS ladder (720p50 where `pc` stops at 540p) but sometimes refuses; `pc` follows.
const MEDIA_SETS: [&str; 2] = ["iptv-all", "pc"];

static NEXT_DATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<script id="__NEXT_DATA__"[^>]*>(.*?)</script>"#).unwrap());

pub fn matches(host: &str) -> bool {
    matches!(host, "bbc.com" | "www.bbc.com" | "bbc.co.uk" | "www.bbc.co.uk" | "m.bbc.co.uk")
}

fn is_pid(s: &str) -> bool {
    s.len() == 8 && s.starts_with(['p', 'b', 'm', 'n', 'w', 'l']) && s.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    /// A programme, clip or Sounds item by pid.
    Pid(String),
    /// A News page that may carry clips.
    News,
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        ["programmes", pid, ..] | ["sounds", "play", pid] | ["music", "clips", pid, ..] if is_pid(pid) => Some(Target::Pid(pid.to_string())),
        ["news", _, ..] => Some(Target::News),
        _ => None,
    }
}

/// One clip of a News page.
#[derive(Debug, PartialEq)]
struct Clip {
    pid: String,
    version: String,
    title: String,
    duration: Option<u64>,
}

fn walk_clips(v: &Value, out: &mut Vec<Clip>) {
    match v {
        Value::Object(o) => {
            if o.get("type").and_then(Value::as_str) == Some("mediaMetadata") {
                let m = &o["model"];
                let version = m.pointer("/versions/0/versionId").and_then(Value::as_str);
                let pid = m["id"].as_str().filter(|p| is_pid(p) && !out.iter().any(|c| c.pid == *p));
                if let (Some(pid), Some(version)) = (pid, version) {
                    out.push(Clip {
                        pid: pid.into(),
                        version: version.into(),
                        title: m["title"].as_str().unwrap_or(pid).trim().into(),
                        duration: m.pointer("/versions/0/duration").and_then(Value::as_u64).filter(|&d| d > 0),
                    });
                }
            }
            o.values().for_each(|c| walk_clips(c, out));
        }
        Value::Array(a) => a.iter().for_each(|c| walk_clips(c, out)),
        _ => {}
    }
}

fn page_clips(html: &str) -> Vec<Clip> {
    let mut out = Vec::new();
    if let Some(data) = NEXT_DATA.captures(html).and_then(|c| serde_json::from_str::<Value>(&c[1]).ok()) {
        walk_clips(&data, &mut out);
    }
    out
}

fn restriction(result: &str) -> String {
    match result {
        "notukerror" | "geolocation" => "This BBC item is not available in your country".into(),
        "selectionunavailable" => "BBC has no stream for this item (it may have expired or be UK-only)".into(),
        other => format!("BBC says: {other}"),
    }
}

/// HLS streams and captions of one media-selector answer.
fn parse_selector(v: &Value) -> Result<(Vec<Format>, Vec<Subtitle>), String> {
    if let Some(r) = v["result"].as_str() {
        return Err(restriction(r));
    }
    let https = |m: &Value, kinds: &[&str]| {
        m["connection"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| c["protocol"] == "https" && kinds.contains(&c["transferFormat"].as_str().unwrap_or("plain")) && c["href"].is_string())
            .and_then(|c| c["href"].as_str().map(str::to_string))
    };
    let (mut formats, mut subtitles): (Vec<Format>, Vec<Subtitle>) = (vec![], vec![]);
    for m in v["media"].as_array().into_iter().flatten() {
        match m["kind"].as_str() {
            Some(kind @ ("video" | "audio")) => {
                let Some(href) = https(m, &["hls"]) else { continue };
                if formats.iter().any(|f| f.url == href) {
                    continue;
                }
                let mut f = hls_format(&href);
                if kind == "audio" {
                    f.vcodec = None;
                    f.ext = "m4a".into();
                }
                formats.push(f);
            }
            Some("captions") => {
                if let Some(href) = https(m, &["plain"]) {
                    subtitles.push(Subtitle { lang: "en".into(), name: "English".into(), url: href, ext: "ttml".into(), auto: false });
                }
            }
            _ => {}
        }
    }
    if formats.is_empty() {
        return Err("BBC offers no HLS stream for this item".into());
    }
    Ok((formats, subtitles))
}

fn select(http: &Http, version: &str) -> Result<(Vec<Format>, Vec<Subtitle>), String> {
    let mut last = "BBC gave no answer".to_string();
    for set in MEDIA_SETS {
        let page = http.get(&format!("{SELECTOR}/{set}/vpid/{version}/format/json"), &[])?;
        let Ok(v) = serde_json::from_str::<Value>(&page.body) else {
            last = format!("BBC returned HTTP {}", page.status);
            continue;
        };
        match parse_selector(&v) {
            Ok(r) => return Ok(r),
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn media(http: &Http, pid: &str, version: &str, title: String, duration: Option<u64>, thumb: Option<String>, url: &str) -> Result<Extracted, String> {
    let (formats, subtitles) = select(http, version)?;
    Ok(Extracted::Media(Media {
        id: pid.into(),
        title,
        uploader: None,
        duration,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: thumb,
        formats,
        subtitles,
        filename: None, live: false,
    }))
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    // Depth 2: plain media discovery only, so a page whose embed points back here cannot loop.
    let Some(t) = target(url) else { return super::generic::extract(http, url, opts, 2) };
    match t {
        Target::Pid(pid) => {
            let page = http.get(&format!("https://www.bbc.co.uk/programmes/{pid}/playlist.json"), &[])?;
            if page.status >= 400 {
                return Err(format!("BBC has no programme or clip {pid} (HTTP {})", page.status));
            }
            let v: Value = serde_json::from_str(&page.body).map_err(|e| format!("BBC's playlist was not JSON: {e}"))?;
            let cfg = &v["defaultAvailableVersion"];
            let version = cfg["pid"].as_str().ok_or("BBC lists no playable version of this item")?;
            let title = [cfg.pointer("/smpConfig/title"), cfg.pointer("/smpConfig/summary")]
                .into_iter()
                .flatten()
                .find_map(Value::as_str)
                .unwrap_or(&pid)
                .to_string();
            let duration = cfg.pointer("/smpConfig/items/0/duration").and_then(Value::as_u64);
            let thumb = v["holdingImage"].as_str().and_then(|i| i.strip_prefix("//")).map(|i| format!("https://{i}"));
            media(http, &pid, version, title, duration, thumb, url)
        }
        Target::News => {
            let page = http.get(url, &[])?;
            if page.status >= 400 {
                return Err(format!("BBC returned HTTP {} for this link", page.status));
            }
            let mut clips = page_clips(&page.body);
            match clips.len() {
                0 => super::generic::extract(http, url, opts, 2).map_err(|_| "This BBC page has no video".to_string()),
                1 => {
                    let c = clips.remove(0);
                    media(http, &c.pid, &c.version, c.title, c.duration, None, url)
                }
                _ => {
                    let id = url.split(['?', '#']).next().unwrap_or(url).trim_end_matches('/').rsplit('/').next().unwrap_or("bbc").to_string();
                    let entries = clips
                        .into_iter()
                        .map(|c| PlaylistEntry { kind: None, url: format!("https://www.bbc.co.uk/programmes/{}", c.pid), title: Some(c.title), thumbnail: None, duration: None })
                        .collect();
                    Ok(Extracted::Playlist(Playlist { id: id.clone(), title: id, extractor: NAME.into(), entries, thumbnail: None }))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn targets() {
        assert!(matches("www.bbc.com") && matches("bbc.co.uk") && !matches("bbci.co.uk"));
        let pid = |p: &str| Some(Target::Pid(p.into()));
        assert_eq!(target("http://www.bbc.co.uk/programmes/b039g8p7"), pid("b039g8p7"));
        assert_eq!(target("https://www.bbc.co.uk/programmes/p028bfkf/player"), pid("p028bfkf"));
        assert_eq!(target("https://www.bbc.co.uk/sounds/play/m0035h6t"), pid("m0035h6t"));
        assert_eq!(target("http://www.bbc.co.uk/music/clips/p022h44b"), pid("p022h44b"));
        assert_eq!(target("https://www.bbc.com/news/videos/ckx27dqq15gjo"), Some(Target::News));
        assert_eq!(target("https://www.bbc.com/news/articles/cm4gn138dl9wo"), Some(Target::News));
        assert_eq!(target("https://www.bbc.co.uk/iplayer/episode/m001abcd"), None);
        assert_eq!(target("https://www.bbc.co.uk/programmes/notapid"), None);
        assert_eq!(target("https://www.bbc.com/news"), None);
    }

    #[test]
    fn page_clips_from_next_data() {
        let html = r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"page":{"blocks":[
          {"blockId":"urn:bbc:ares::clip:p0ptf21d","type":"mediaMetadata","model":{"id":"p0ptf21d","subType":"clip","format":"video","title":"Watch: swap",
           "versions":[{"versionId":"p0ptf21q","types":["Original"],"duration":59}]}},
          {"type":"mediaMetadata","model":{"id":"p0ptf21d","versions":[{"versionId":"dup"}]}},
          {"type":"mediaMetadata","model":{"id":"p0ptg57z","title":"Second","versions":[{"versionId":"p0ptg57y","duration":0}]}},
          {"type":"mediaMetadata","model":{"id":"p0pt8581"}}]}}}</script>"#;
        let c = page_clips(html);
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].pid.as_str(), c[0].version.as_str(), c[0].duration), ("p0ptf21d", "p0ptf21q", Some(59)));
        assert_eq!((c[1].title.as_str(), c[1].duration), ("Second", None));
        assert!(page_clips("<html></html>").is_empty());
    }

    #[test]
    fn selector_hls_and_captions() {
        let v = json!({"media": [
          {"kind": "thumbnails", "connection": [{"protocol": "https", "transferFormat": "plain", "href": "https://t/x.xml"}]},
          {"kind": "video", "bitrate": "8490", "width": "1920", "height": "1080", "encoding": "h264", "connection": [
             {"transferFormat": "hls", "protocol": "http", "href": "http://v/x.m3u8"},
             {"transferFormat": "hls", "protocol": "https", "href": "https://v/x.m3u8"},
             {"transferFormat": "dash", "protocol": "https", "href": "https://v/x.mpd"}]},
          {"kind": "captions", "connection": [{"protocol": "https", "href": "https://s/x.xml"}]}]});
        let (f, s) = parse_selector(&v).unwrap();
        assert_eq!(f.len(), 1);
        // The selector's own height and bitrate describe the ladder's top, not the playlist: left to the HLS master.
        assert_eq!((f[0].url.as_str(), f[0].height), ("https://v/x.m3u8", None));
        assert_eq!((s[0].url.as_str(), s[0].ext.as_str()), ("https://s/x.xml", "ttml"));
    }

    #[test]
    fn selector_audio_and_errors() {
        let v = json!({"media": [{"kind": "audio", "bitrate": 320, "connection": [{"transferFormat": "hls", "protocol": "https", "href": "https://a/x.m3u8"}]}]});
        let (f, _) = parse_selector(&v).unwrap();
        assert_eq!((f[0].vcodec.clone(), f[0].ext.as_str()), (None, "m4a"));
        assert!(parse_selector(&json!({"result": "notukerror"})).unwrap_err().contains("not available in your country"));
        assert!(parse_selector(&json!({"result": "selectionunavailable"})).unwrap_err().contains("expired"));
        assert!(parse_selector(&json!({"media": []})).is_err());
    }
}
