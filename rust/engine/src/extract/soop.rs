//! SOOP (formerly AfreecaTV) VODs: `vod.sooplive.com/player/<id>` and the legacy
//! `/PLAYER/STATION/<id>`. The mobile API's `station/video/a/view` answers a logged-out POST with
//! the VOD's metadata and one HLS playlist per part (the HLS carries its own `ut` expiry token).
//! Multi-part VODs become a playlist of `?part=<n>` links. Subscriber-only, private, removed and
//! adult-gated VODs (those need the site's CloudFront cookie flow or a sign-in) fail with a reason.
//! Live channels (`play.sooplive.com`) are not supported.
//!
//! Independent implementation; yt-dlp's `afreecatv.py` (Unlicense) was read for the endpoint, its
//! form fields and the error codes, but not for its subscriber cookie refresh.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options, Playlist, PlaylistEntry};
use serde_json::Value;

pub const NAME: &str = "soop";

pub fn matches(host: &str) -> bool {
    host == "vod.sooplive.com"
}

/// `(title number, part number)` from a VOD link.
fn video_ref(url: &str) -> Option<(String, Option<usize>)> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<String> = u.path_segments()?.filter(|s| !s.is_empty()).map(str::to_ascii_lowercase).collect();
    let id = match segs.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["player", id] | ["player", "station", id] => id.to_string(),
        _ => return None,
    };
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let part = u.query_pairs().find(|(k, _)| k == "part").and_then(|(_, v)| v.parse().ok()).filter(|&p| p >= 1);
    Some((id, part))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, part) = video_ref(url).ok_or("Unsupported SOOP link: expected a VOD (vod.sooplive.com/player/<id>); live channels are not supported")?;
    let referer = format!("https://vod.sooplive.com/player/{id}");
    let page = http.post(
        "https://api.m.sooplive.com/station/video/a/view",
        &[("Referer", referer.as_str()), ("Content-Type", "application/x-www-form-urlencoded")],
        &format!("nTitleNo={id}&nApiLevel=10"),
    )?;
    if page.status >= 400 {
        return Err(format!("SOOP returned HTTP {} for this VOD", page.status));
    }
    let doc: Value = serde_json::from_str(&page.body).map_err(|e| format!("SOOP's API gave invalid JSON: {e}"))?;
    from_doc(&doc, &id, part, url)
}

fn from_doc(doc: &Value, id: &str, part: Option<usize>, url: &str) -> Result<Extracted, String> {
    let d = &doc["data"];
    match d["code"].as_i64() {
        Some(-6221) => return Err("This SOOP VOD does not exist".into()),
        Some(-6205) => return Err("This SOOP VOD is private".into()),
        _ => {}
    }
    if !d.is_object() {
        return Err("SOOP gave no data for this VOD".into());
    }
    if d["sub_upload_type"].as_str().is_some_and(|s| !s.is_empty()) {
        return Err("This SOOP VOD is for subscribers only".into());
    }
    let files: Vec<&Value> = d["files"].as_array().into_iter().flatten().filter(|f| f["file"].as_str().is_some_and(|u| u.starts_with("https://"))).collect();
    if files.is_empty() {
        return Err(if d["adult_status"] == "notLogin" {
            "This SOOP VOD is age-restricted (adults only) and needs a sign-in".into()
        } else {
            "SOOP gave no playable files for this VOD".to_string()
        });
    }
    let title = d["title"].as_str().map(str::trim).filter(|t| !t.is_empty()).unwrap_or(id).to_string();
    if files.len() > 1 && part.is_none() {
        let base = url.split(['?', '#']).next().unwrap_or(url);
        return Ok(Extracted::Playlist(Playlist {
            id: id.into(),
            title,
            extractor: NAME.into(),
            entries: (1..=files.len()).map(|n| PlaylistEntry { kind: None, url: format!("{base}?part={n}"), title: Some(format!("part {n}")), thumbnail: None, duration: None }).collect(),
            thumbnail: None,
        }));
    }
    let n = part.unwrap_or(1);
    let file = files.get(n - 1).ok_or_else(|| format!("This SOOP VOD has {} part(s); part {n} does not exist", files.len()))?;
    let file_url = file["file"].as_str().unwrap_or_default();
    let ext = ytdlp_utils::determine_ext(file_url, "");
    let mut format = if ext == "m3u8" || ext.is_empty() {
        hls_format(file_url)
    } else {
        super::file_format("http", file_url, &ext)
    };
    format.headers.push(("Referer".into(), "https://vod.sooplive.com/".into()));
    let ms = |v: &Value| v.as_u64().map(|ms| ms / 1000);
    Ok(Extracted::Media(Media {
        id: if files.len() > 1 { format!("{id}_{n}") } else { id.into() },
        title: if files.len() > 1 { format!("{title} (part {n})") } else { title },
        uploader: d["writer_nick"].as_str().map(str::to_string),
        duration: ms(&file["duration"]).or_else(|| ms(&d["total_file_duration"])),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: d["thumb"].as_str().filter(|t| t.starts_with("https://")).map(str::to_string),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;
    use serde_json::json;

    #[test]
    fn refs() {
        assert!(matches("vod.sooplive.com") && !matches("play.sooplive.com"));
        assert_eq!(video_ref("https://vod.sooplive.com/player/192805325"), Some(("192805325".into(), None)));
        assert_eq!(video_ref("https://vod.sooplive.com/PLAYER/STATION/20515605"), Some(("20515605".into(), None)));
        assert_eq!(video_ref("https://vod.sooplive.com/player/192805325?part=2"), Some(("192805325".into(), Some(2))));
        assert_eq!(video_ref("https://vod.sooplive.com/player/192805325/catchstory"), None);
        assert_eq!(video_ref("https://vod.sooplive.com/player/abc"), None);
    }

    /// Trimmed from the API's answer for title 20515605 (2026-12-16).
    fn doc() -> Value {
        json!({"result": 1, "data": {"title": "혼자사는여자집", "bj_id": "dasl8121", "writer_nick": "♥이슬이",
            "thumb": "https://videoimg.afreecatv.com/php/SnapshotLoad.php?rowKey=20170411_x_h_r",
            "total_file_duration": 213000, "sub_upload_type": "", "adult_status": "pass",
            "files": [{"duration": 213000, "file": "https://vod-normal-global-cdn-z02.sooplive.com/spkt/highlight/20170411/999/X_A.mp4/manifest.m3u8?rp=o00&ut=1", "file_type": "NORMAL"}]}})
    }

    #[test]
    fn single_part() {
        let Extracted::Media(m) = from_doc(&doc(), "20515605", None, "u").unwrap() else { panic!() };
        assert_eq!((m.title.as_str(), m.id.as_str(), m.duration, m.uploader.as_deref()), ("혼자사는여자집", "20515605", Some(213), Some("♥이슬이")));
        assert_eq!(m.formats[0].protocol, Protocol::Hls);
        assert!(m.formats[0].url.contains("manifest.m3u8"));
        let mut mp4 = doc();
        mp4["data"]["files"][0]["file"] = json!("https://cdn.sooplive.com/v/clip.mp4");
        let Extracted::Media(m2) = from_doc(&mp4, "20515605", None, "u").unwrap() else { panic!() };
        assert_eq!((m2.formats[0].protocol, m2.formats[0].ext.as_str()), (Protocol::Https, "mp4"));
    }

    #[test]
    fn multi_part() {
        let mut d = doc();
        let f = d["data"]["files"][0].clone();
        d["data"]["files"] = json!([f.clone(), f]);
        let Extracted::Playlist(p) = from_doc(&d, "1", None, "https://vod.sooplive.com/player/1?x=y").unwrap() else { panic!() };
        assert_eq!(p.entries.len(), 2);
        assert_eq!(p.entries[1].url, "https://vod.sooplive.com/player/1?part=2");
        let Extracted::Media(m) = from_doc(&d, "1", Some(2), "u").unwrap() else { panic!() };
        assert_eq!((m.id.as_str(), m.title.as_str()), ("1_2", "혼자사는여자집 (part 2)"));
        assert!(from_doc(&d, "1", Some(3), "u").is_err());
    }

    #[test]
    fn refusals() {
        assert!(from_doc(&json!({"result": -1, "data": {"code": -6205}}), "1", None, "u").unwrap_err().contains("private"));
        assert!(from_doc(&json!({"result": -1, "data": {"code": -6221}}), "1", None, "u").unwrap_err().contains("does not exist"));
        let mut d = doc();
        d["data"]["sub_upload_type"] = json!("all_board");
        assert!(from_doc(&d, "1", None, "u").unwrap_err().contains("subscribers"));
        let mut d = doc();
        d["data"]["files"] = json!([]);
        d["data"]["adult_status"] = json!("notLogin");
        assert!(from_doc(&d, "1", None, "u").unwrap_err().contains("age-restricted"));
    }
}
