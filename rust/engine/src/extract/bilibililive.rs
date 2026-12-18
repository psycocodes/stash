//! Bilibili live rooms (`live.bilibili.com/<room>`, `/h5/<room>`, `/blanc/<room>`): the H.264 HLS
//! playlist from the room's play info, which the downloader records until the stream ends or
//! Ctrl-C. Short room ids are mapped to the real id first. Offline, locked and password-protected
//! rooms fail with a message. Replays (`live_status` 2) are not live and fail.
//!
//! Independent implementation; no yt-dlp source was read. Verified live on 2026-12-15, logged out:
//! `room_init?id=510` (short id 510 is room 80397, `live_status` 1), `get_info` (title, `user_cover`)
//! and `getRoomPlayInfo` (`ts` and `fmp4` `http_hls` streams, each in avc and hevc; URL is
//! host + base_url + extra). The `getList` listing answered code -352 (risk control) and is not used.
//! Verified 2026-12-16 from India with no VPN (a live room, logged out): the `ts` playlist and a
//! recording stopped with Ctrl-C (h264 1280x720 + aac, 16 s, ffmpeg decode clean). The bilivideo
//! CDN sent no bytes on 2026-12-15, so segment delivery from this network is not always reliable.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::Value;

pub const NAME: &str = "bilibililive";

const API: &str = "https://api.live.bilibili.com";
const REFERER: (&str, &str) = ("Referer", "https://live.bilibili.com/");

pub fn matches(host: &str) -> bool {
    host == "live.bilibili.com"
}

/// The numeric room id from `/<id>`, `/h5/<id>` or `/blanc/<id>`.
fn room_id(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let id = match segs.as_slice() {
        [id] | ["h5" | "blanc", id] => *id,
        _ => return None,
    };
    (id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

/// `data` of a public API answer; Bilibili reports failures as a non-zero `code` with HTTP 200.
fn api(http: &Http, path: &str) -> Result<Value, String> {
    let v = http.get_json(&format!("{API}{path}"), &[REFERER]).map_err(|e| format!("Bilibili live request failed: {e}"))?;
    match v["code"].as_i64() {
        Some(0) => Ok(v["data"].clone()),
        _ => Err(format!("Bilibili live API error {}: {}", v["code"], v["message"].as_str().unwrap_or("no message"))),
    }
}

/// The H.264 HLS playlist: `ts` first, then `fmp4`. HEVC is not used (`hls_format` is avc).
fn hls_url(play: &Value) -> Option<String> {
    let streams = play.pointer("/playurl_info/playurl/stream")?.as_array()?;
    let hls = streams.iter().find(|s| s["protocol_name"] == "http_hls")?;
    ["ts", "fmp4"].iter().find_map(|name| {
        let fmt = hls["format"].as_array()?.iter().find(|f| f["format_name"] == *name)?;
        let c = fmt["codec"].as_array()?.iter().find(|c| c["codec_name"] == "avc")?;
        let host = c["url_info"][0]["host"].as_str()?;
        Some(format!("{host}{}{}", c["base_url"].as_str()?, c["url_info"][0]["extra"].as_str()?))
    })
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let short = room_id(url).ok_or("Unsupported Bilibili live link: expected live.bilibili.com/<room id>")?;
    let init = api(http, &format!("/room/v1/Room/room_init?id={short}"))?;
    let id = init["room_id"].as_u64().ok_or("Bilibili gave no room id")?;
    if init["live_status"].as_i64() != Some(1) {
        return Err(format!("Bilibili live room {id} is not live"));
    }
    if init["is_locked"].as_bool().unwrap_or(false) {
        return Err(format!("Bilibili live room {id} is locked"));
    }
    if init["encrypted"].as_bool().unwrap_or(false) && !init["pwd_verified"].as_bool().unwrap_or(false) {
        return Err(format!("Bilibili live room {id} is password-protected"));
    }
    // Title and cover are optional: the stream downloads without them.
    let info = api(http, &format!("/room/v1/Room/get_info?room_id={id}")).unwrap_or(Value::Null);
    let query = "protocol=0,1&format=0,1,2&codec=0,1&qn=10000&platform=web&ptype=8";
    let play = api(http, &format!("/xlive/web-room/v2/index/getRoomPlayInfo?room_id={id}&{query}"))?;
    let src = hls_url(&play).ok_or_else(|| format!("Bilibili live room {id} gave no H.264 HLS stream"))?;
    let mut format = hls_format(&src);
    format.headers.push((REFERER.0.into(), REFERER.1.into()));
    Ok(Extracted::Media(Media {
        id: id.to_string(),
        title: info["title"].as_str().filter(|t| !t.is_empty()).map_or_else(|| format!("Bilibili live room {id}"), str::to_string),
        uploader: None,
        duration: None,
        extractor: NAME.into(),
        webpage_url: url.into(),
        thumbnail: info["user_cover"].as_str().filter(|t| !t.is_empty()).map(str::to_string),
        formats: vec![format],
        subtitles: vec![],
        filename: None, live: true,
    }))
}

#[cfg(test)]
mod tests {
    use super::{hls_url, matches, room_id};
    use serde_json::json;

    #[test]
    fn room_ids() {
        assert_eq!(room_id("https://live.bilibili.com/510").as_deref(), Some("510"));
        assert_eq!(room_id("https://live.bilibili.com/510/").as_deref(), Some("510"));
        assert_eq!(room_id("https://live.bilibili.com/h5/80397?share_source=x").as_deref(), Some("80397"));
        assert_eq!(room_id("https://live.bilibili.com/blanc/80397").as_deref(), Some("80397"));
        assert_eq!(room_id("https://live.bilibili.com/"), None);
        assert_eq!(room_id("https://live.bilibili.com/510abc"), None);
        assert_eq!(room_id("https://live.bilibili.com/foo/510"), None);
        assert_eq!(room_id("https://live.bilibili.com/h5/"), None);
    }

    #[test]
    fn hosts() {
        assert!(matches("live.bilibili.com"));
        assert!(!matches("www.bilibili.com"));
        assert!(!matches("bilibili.com"));
    }

    #[test]
    fn picks_h264_ts_then_fmp4() {
        let play = json!({"playurl_info": {"playurl": {"stream": [
            {"protocol_name": "http_stream", "format": [{"format_name": "flv", "codec": [
                {"codec_name": "avc", "base_url": "/x.flv?", "url_info": [{"host": "https://h", "extra": "a=1"}]}]}]},
            {"protocol_name": "http_hls", "format": [
                {"format_name": "ts", "codec": [{"codec_name": "hevc", "base_url": "/t.m3u8?", "url_info": [{"host": "https://h", "extra": "e=1"}]}]},
                {"format_name": "fmp4", "codec": [{"codec_name": "avc", "base_url": "/f/index.m3u8?", "url_info": [{"host": "https://h2", "extra": "e=2"}]}]}
            ]}
        ]}}});
        assert_eq!(hls_url(&play).as_deref(), Some("https://h2/f/index.m3u8?e=2"));
        assert_eq!(hls_url(&json!({"playurl_info": null})), None);
    }
}
