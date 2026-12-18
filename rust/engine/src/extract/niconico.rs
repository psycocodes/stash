//! Niconico (ニコニコ動画) videos as a guest: metadata from `api/watch/v3_guest`, then an
//! `access-rights/hls` grant for the "domand" HLS stream. The media playlists, AES-128 keys and
//! segments need the `domand_bid` cookie that the grant sets.
//!
//! Independent implementation; yt-dlp's `niconico.py` (Unlicense) was read for the endpoints and
//! headers. Verified live on 2026-12-15.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::{json, Value};

pub const NAME: &str = "niconico";

const FRONTEND: [(&str, &str); 2] = [("X-Frontend-ID", "6"), ("X-Frontend-Version", "0")];

pub fn matches(host: &str) -> bool {
    matches!(host, "nicovideo.jp" | "www.nicovideo.jp" | "sp.nicovideo.jp" | "embed.nicovideo.jp" | "nico.ms")
}

fn video_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let re = if u.host_str() == Some("nico.ms") { r"^/((?:[a-z]{2})?\d+)" } else { r"^/(?:watch|shorts)/((?:[a-z]{2})?\d+)" };
    Regex::new(re).unwrap().captures(u.path()).map(|c| c[1].to_string())
}

fn millis() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let id = video_id(url).ok_or("Unsupported Niconico link: expected a video (…/watch/sm…)")?;
    let page = http.get(&format!("https://www.nicovideo.jp/api/watch/v3_guest/{id}?actionTrackId=AAAAAAAAAA_{}", millis()), &FRONTEND)?;
    let r: Value = serde_json::from_str(&page.body).map_err(|_| format!("Niconico answered HTTP {} without data", page.status))?;
    let d = &r["data"];
    if r.pointer("/meta/status").and_then(Value::as_u64) != Some(200) {
        let code = r.pointer("/meta/errorCode").and_then(Value::as_str).unwrap_or("");
        return Err(match (code, d["reasonCode"].as_str()) {
            (_, Some("DOMESTIC_VIDEO" | "HIGH_RISK_COUNTRY_VIDEO")) => "This Niconico video is only available in Japan".into(),
            (_, Some(reason @ ("CHANNEL_MEMBER_ONLY" | "HARMFUL_VIDEO" | "HIDDEN_VIDEO" | "PPV_VIDEO" | "PREMIUM_ONLY"))) => {
                format!("This Niconico video needs an account ({reason})")
            }
            ("NOT_FOUND", _) => "This Niconico video does not exist or was removed".into(),
            _ => format!("Niconico refused: {}", if code.is_empty() { "unknown error" } else { code }),
        });
    }
    let dm = d.pointer("/media/domand").ok_or("This Niconico video has no guest stream (it may need an account)")?;
    let available = |k: &str| -> Vec<Value> { dm[k].as_array().into_iter().flatten().filter(|v| v["isAvailable"] == true && v["id"].is_string()).cloned().collect() };
    let (videos, audios) = (available("videos"), available("audios"));
    let key = dm["accessRightKey"].as_str().ok_or("Niconico gave no stream access key")?;
    let track = d.pointer("/client/watchTrackId").and_then(Value::as_str).ok_or("Niconico gave no track id")?;
    if videos.is_empty() || audios.is_empty() {
        return Err("This Niconico video has no stream available to guests".into());
    }
    let outputs: Vec<Value> = videos.iter().flat_map(|v| audios.iter().map(move |a| json!([v["id"], a["id"]]))).collect();
    let mut h: Vec<(&str, &str)> = FRONTEND.to_vec();
    h.extend([("X-Access-Right-Key", key), ("X-Request-With", "https://www.nicovideo.jp"), ("Content-Type", "application/json"), ("Accept", "application/json;charset=utf-8")]);
    let grant = http.post(&format!("https://nvapi.nicovideo.jp/v1/watch/{id}/access-rights/hls?actionTrackId={track}"), &h, &json!({ "outputs": outputs }).to_string())?;
    let g: Value = serde_json::from_str(&grant.body).map_err(|_| format!("Niconico stream grant failed (HTTP {})", grant.status))?;
    let master = g.pointer("/data/contentUrl").and_then(Value::as_str).ok_or("Niconico did not grant a stream")?;
    let mut f = hls_format(master);
    f.height = videos.iter().filter_map(|v| v["height"].as_u64()).max().map(|h| h as u32);
    if !grant.cookies.is_empty() {
        f.headers.push(("Cookie".into(), grant.cookies.clone()));
    }
    let v = &d["video"];
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: v["title"].as_str().unwrap_or(&id).to_string(),
        uploader: d.pointer("/owner/nickname").or(d.pointer("/channel/name")).and_then(Value::as_str).map(str::to_string),
        duration: v["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: format!("https://www.nicovideo.jp/watch/{id}"),
        thumbnail: v.pointer("/thumbnail/largeUrl").or(v.pointer("/thumbnail/url")).and_then(Value::as_str).map(str::to_string),
        formats: vec![f],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids() {
        assert_eq!(super::video_id("https://www.nicovideo.jp/watch/sm22312215").as_deref(), Some("sm22312215"));
        assert_eq!(super::video_id("https://sp.nicovideo.jp/watch/so38016254?ref=x").as_deref(), Some("so38016254"));
        assert_eq!(super::video_id("https://www.nicovideo.jp/watch/1406370519").as_deref(), Some("1406370519"));
        assert_eq!(super::video_id("https://nico.ms/sm9").as_deref(), Some("sm9"));
        assert_eq!(super::video_id("https://www.nicovideo.jp/user/1"), None);
    }
}
