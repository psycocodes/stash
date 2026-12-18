//! FIFA+ videos (`fifa.com/<lang>/watch/<id>`, older `fifa.com/fifaplus/<lang>/watch/<id>`).
//!
//! FIFA's content API (`cxm-api.fifa.com/fifaplusweb/api/videoPlayerData/<id>`) returns the title,
//! duration and the "preplay" parameters of the Uplynk (Verizon) CDN. Those are already signed by
//! FIFA; this code only appends them to the preplay URL, it computes no signature. The preplay
//! answer carries `playURL`, a plain HLS master with several audio languages. The single-asset
//! endpoint `preplay/<contentId>.json` answers 200; the `multiple.json` form that yt-dlp's
//! `fifa.py` (Unlicense) still uses answers 403. Videos flagged `requiresDRM` are refused.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;

pub const NAME: &str = "fifa";

const API: &str = "https://cxm-api.fifa.com/fifaplusweb/api";

pub fn matches(host: &str) -> bool {
    matches!(host, "fifa.com" | "www.fifa.com")
}

fn valid_prefix(s: &str) -> bool {
    s == "fifaplus" || s.split('-').all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// The video entry id when the link is a FIFA+ watch page (`.../watch/[<category>/]<id>`).
fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let pos = segs.iter().position(|s| *s == "watch")?;
    let id = segs.last().filter(|_| pos + 1 < segs.len())?;
    (id.bytes().all(|b| b.is_ascii_alphanumeric()) && segs.iter().take(pos).all(|s| valid_prefix(s))).then(|| id.to_string())
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let Some(id) = video_id(url) else {
        // Depth 2: plain media discovery only, so a page whose embed points back here cannot loop.
        return super::generic::extract(http, url, opts, 2);
    };
    let page = http.get(&format!("{API}/videoPlayerData/{id}"), &[])?;
    if page.status == 404 {
        return Err("FIFA+ has no video with this id".into());
    }
    if page.status >= 400 {
        return Err(format!("FIFA+ returned HTTP {} for this video", page.status));
    }
    let data: Value = serde_json::from_str(&page.body).map_err(|e| format!("FIFA+ sent an unreadable video description: {e}"))?;
    let play_url = preplay_url(&data)?;
    let preplay = http.get_json(&play_url, &[]).map_err(|e| format!("FIFA+ would not start this video: {e}"))?;
    from_data(&data, &preplay, &id, url)
}

/// The signed single-asset preplay URL built from the API's `preplayParameters`.
fn preplay_url(data: &Value) -> Result<String, String> {
    if data["requiresDRM"].as_bool() == Some(true) {
        return Err("This FIFA+ video is DRM-protected, which this app cannot play".into());
    }
    let p = &data["preplayParameters"];
    let get = |k: &str| p[k].as_str().filter(|s| !s.is_empty());
    let (Some(cid), Some(query), Some(sig)) = (get("contentId"), get("queryStr"), get("signature")) else {
        return Err("This FIFA+ video has no playable stream".into());
    };
    if !cid.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("This FIFA+ video has an unexpected stream id".into());
    }
    Ok(format!("https://content.uplynk.com/preplay/{cid}.json?{query}&sig={sig}"))
}

fn from_data(data: &Value, preplay: &Value, id: &str, url: &str) -> Result<Extracted, String> {
    if preplay["drm"]["required"].as_bool() == Some(true) {
        return Err("This FIFA+ video is DRM-protected, which this app cannot play".into());
    }
    let play = preplay["playURL"].as_str().filter(|u| u.starts_with("https://")).ok_or("This FIFA+ video has no playable stream")?;
    let title = data["title"].as_str().map(str::trim).filter(|s| !s.is_empty()).unwrap_or(id);
    Ok(Extracted::Media(Media {
        id: id.into(),
        title: title.into(),
        uploader: None,
        duration: data["duration"].as_f64().filter(|&d| d > 0.0).map(|d| d.round() as u64),
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: data["videoPosterImage"]["src"].as_str().filter(|u| u.starts_with("https://")).map(str::to_string),
        formats: vec![hls_format(play)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = r#"{"title":"Italy v France | Final","duration":8165.119999999555,"requiresDRM":false,
        "videoPosterImage":{"src":"https://digitalhub.fifa.com/transform/x/poster"},
        "preplayParameters":{"contentId":"4069839264284141bc2f06e45b37e7d0","queryStr":"v=2&tc=1%2C-1&cid=4069","signature":"a7d1"}}"#;

    #[test]
    fn hosts_and_ids() {
        assert!(matches("www.fifa.com") && matches("fifa.com") && !matches("api.fifa.com"));
        for (u, id) in [
            ("https://www.fifa.com/fifaplus/en/watch/7on10qPcnyLajDDU3ntg6y", Some("7on10qPcnyLajDDU3ntg6y")),
            ("https://www.fifa.com/en/watch/7on10qPcnyLajDDU3ntg6y?x=1", Some("7on10qPcnyLajDDU3ntg6y")),
            ("https://www.fifa.com/en-GB/watch/7on10qPcnyLajDDU3ntg6y", Some("7on10qPcnyLajDDU3ntg6y")),
            ("https://www.fifa.com/fifaplus/fr/watch/classic-goals/3C6gQH9C2DLwzNx7BMRQdp", Some("3C6gQH9C2DLwzNx7BMRQdp")),
            ("https://www.fifa.com/en/watch", None),
            ("https://www.fifa.com/en/tournaments", None),
        ] {
            assert_eq!(video_id(u).as_deref(), id, "{u}");
        }
    }

    #[test]
    fn preplay_and_media() {
        let data: Value = serde_json::from_str(DATA).unwrap();
        assert_eq!(
            preplay_url(&data).unwrap(),
            "https://content.uplynk.com/preplay/4069839264284141bc2f06e45b37e7d0.json?v=2&tc=1%2C-1&cid=4069&sig=a7d1"
        );
        let preplay = serde_json::json!({"playURL": "https://content-aaps1-up-1.uplynk.com/preplay2/x/y/z.m3u8?pbs=1"});
        let Extracted::Media(m) = from_data(&data, &preplay, "7on10", "https://www.fifa.com/en/watch/7on10").unwrap() else { panic!() };
        assert_eq!((m.title.as_str(), m.duration), ("Italy v France | Final", Some(8165)));
        assert_eq!(m.formats[0].url, "https://content-aaps1-up-1.uplynk.com/preplay2/x/y/z.m3u8?pbs=1");
    }

    #[test]
    fn refused_videos() {
        let mut data: Value = serde_json::from_str(DATA).unwrap();
        data["requiresDRM"] = Value::Bool(true);
        assert!(preplay_url(&data).unwrap_err().contains("DRM"));
        assert!(from_data(&serde_json::json!({}), &serde_json::json!({"drm":{"required":true},"playURL":"https://x/y.m3u8"}), "i", "u").unwrap_err().contains("DRM"));
        assert!(preplay_url(&serde_json::json!({"preplayParameters": {}})).is_err());
        assert!(from_data(&serde_json::json!({}), &serde_json::json!({}), "i", "u").is_err());
    }
}
