//! Picarto.tv live channels (`picarto.tv/<channel>`) and VODs
//! (`picarto.tv/<channel>/videos/<id>`, `picarto.tv/<channel>/profile/videos/<id>`,
//! `picarto.tv/videopopout/<id>`).
//!
//! Live channels query Picarto's public GraphQL endpoint (`ptvintern.picarto.tv/ptvapi`) for
//! channel metadata and `getLoadBalancerUrl`, then fetch `/stream/json_<stream_name>.js` over
//! HTTPS from that edge server to get the live HLS playlist (`duration: None`, recorded until the
//! stream ends or Ctrl-C). VODs query `video(id: $id)` for `file_name` and build
//! `https://<host>/stream/hls/<file_name>/index.m3u8` from `video_recording_image_url`'s host.
//! Offline, missing, 18+ (adult) and private/password-protected channels and VODs fail with a
//! clear error; no sign-in or bypass is attempted.
//!
//! Independent implementation; yt-dlp's `picarto.py` (Unlicense) was read for the GraphQL
//! endpoint, load-balancer JSON path and VOD HLS URL template. Verified live on 2026-12-15:
//! - Public live channel `FattyNite` (found via `api.picarto.tv/api/v1/online?adult=false&gaming=true`):
//!   `channel` + `getLoadBalancerUrl` returned `http://edge1-eu-west.picarto.tv`,
//!   `json_golive+FattyNite.js` gave `https://edge1-eu-west.picarto.tv/stream/hls/golive%2bFattyNite/index.m3u8`,
//!   and that playlist returned `#EXTM3U` (1980x1080 60fps).
//! - Public VOD `400347` (`DrechuArt`): `video(id: "400347")` returned
//!   `govod+golive+DrechuArt_2020.09.28.01.35.22.mkv` on `recording-eu-1.picarto.tv`, and its
//!   `index.m3u8` returned `#EXTM3U` (1280x720).
//! - Offline channel `Setz` returned `online: false`; adult channel `Rman00illust00manga` returned
//!   `adult: true`.
//! - UNVERIFIED: `private: true` on a live channel or VOD (none were listed online during checks),
//!   and `videopopout/<id>` on a current numeric VOD id (the legacy `.flv` test id returned `null`).

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use serde_json::{Value, json};

pub const NAME: &str = "picarto";

const API: &str = "https://ptvintern.picarto.tv/ptvapi";

const CHANNEL_QUERY: &str = r#"query($name: String!) {
  channel(name: $name) {
    id
    name
    title
    online
    adult
    private
    stream_name
  }
  getLoadBalancerUrl(channel_name: $name) {
    url
  }
}"#;

const VIDEO_QUERY: &str = r#"query($id: ID!) {
  video(id: $id) {
    id
    title
    adult
    private
    file_name
    video_recording_image_url
    duration
    channel {
      name
    }
  }
}"#;

pub fn matches(host: &str) -> bool {
    matches!(host, "picarto.tv" | "www.picarto.tv")
}

#[derive(Debug, PartialEq)]
enum Target {
    Live(String),
    Vod(String),
}

/// Top-level site pages on `picarto.tv` that are not channel names.
const PAGES: &[&str] = &[
    "about",
    "api",
    "blog",
    "browse",
    "categories",
    "chatpopout",
    "communities",
    "contact",
    "dashboard",
    "dmca",
    "explore",
    "followers",
    "following",
    "help",
    "jobs",
    "login",
    "logout",
    "messages",
    "notifications",
    "press",
    "privacy",
    "recordings",
    "register",
    "search",
    "settings",
    "shop",
    "site",
    "streampopout",
    "subscriptions",
    "support",
    "tags",
    "terms",
    "videopopout",
];

fn valid_channel(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        ["videopopout", id] if !id.is_empty() => Some(Target::Vod((*id).to_string())),
        [ch, "videos", id] | [ch, "profile", "videos", id] if valid_channel(ch) && !id.is_empty() => {
            Some(Target::Vod((*id).to_string()))
        }
        [ch] if valid_channel(ch) && !PAGES.contains(&ch.to_ascii_lowercase().as_str()) => {
            Some(Target::Live((*ch).to_string()))
        }
        _ => None,
    }
}

fn gql(http: &Http, query: &str, variables: Value) -> Result<Value, String> {
    let v = http
        .post_json(API, &[("Accept", "application/json")], &json!({ "query": query, "variables": variables }))
        .map_err(|e| format!("Picarto API request failed: {e}"))?;
    if v["data"].is_null() {
        if let Some(msg) = v.pointer("/errors/0/message").and_then(Value::as_str) {
            return Err(format!("Picarto API error: {msg}"));
        }
    }
    Ok(v["data"].clone())
}

fn json_id(v: &Value, fallback: &str) -> String {
    v.as_u64()
        .map(|n| n.to_string())
        .or_else(|| v.as_str().filter(|s| !s.is_empty()).map(str::to_string))
        .unwrap_or_else(|| fallback.to_string())
}

fn check_restrictions(kind: &str, label: &str, obj: &Value) -> Result<(), String> {
    if obj["private"].as_bool().unwrap_or(false) {
        return Err(format!("This Picarto {kind} ({label}) is private or password-protected"));
    }
    if obj["adult"].as_bool().unwrap_or(false) {
        return Err(format!("This Picarto {kind} ({label}) is 18+ (adult-restricted) and requires sign-in"));
    }
    Ok(())
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match target(url) {
        Some(Target::Live(channel)) => live(http, &channel),
        Some(Target::Vod(id)) => vod(http, &id, url),
        None => Err("Unsupported Picarto link: expected a channel (picarto.tv/<channel>) or VOD (picarto.tv/<channel>/videos/<id>)".into()),
    }
}

fn live(http: &Http, channel: &str) -> Result<Extracted, String> {
    let data = gql(http, CHANNEL_QUERY, json!({ "name": channel }))?;
    let c = &data["channel"];
    if !c.is_object() {
        return Err(format!("Picarto channel '{channel}' was not found"));
    }
    let name = c["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(channel);
    check_restrictions("channel", name, c)?;
    let is_online = c["online"].as_bool().unwrap_or_else(|| c["online"].as_i64().unwrap_or(0) != 0);
    if !is_online {
        return Err(format!("This Picarto channel ({name}) is not live right now"));
    }
    let lb_raw = data
        .pointer("/getLoadBalancerUrl/url")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("Picarto gave no stream server for this channel")?;
    let mut lb = url::Url::parse(lb_raw).map_err(|_| "Picarto gave an invalid stream server URL")?;
    let _ = lb.set_scheme("https");
    let lb_base = lb.as_str().trim_end_matches('/');
    let stream_name = c["stream_name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("Picarto gave no stream name for this channel")?;
    let cdn = http
        .get_json(&format!("{lb_base}/stream/json_{stream_name}.js"), &[])
        .map_err(|e| format!("Picarto stream info could not be loaded: {e}"))?;
    if let Some(err) = cdn["error"].as_str().filter(|s| !s.is_empty()) {
        return Err(format!("Picarto stream is unavailable: {err}"));
    }
    let hls = cdn["source"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .find(|s| s["type"] == "html5/application/vnd.apple.mpegurl")
                .and_then(|s| s["url"].as_str())
                .filter(|u| u.starts_with("http"))
        })
        .ok_or("Picarto gave no HLS stream for this channel")?;
    Ok(Extracted::Media(Media {
        id: name.to_string(),
        title: c["title"]
            .as_str()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map_or_else(|| format!("{name} live"), str::to_string),
        uploader: Some(name.to_string()),
        duration: None,
        extractor: NAME.into(),
        webpage_url: format!("https://picarto.tv/{name}"),
        thumbnail: None,
        formats: vec![hls_format(hls)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn vod(http: &Http, id: &str, url: &str) -> Result<Extracted, String> {
    let data = gql(http, VIDEO_QUERY, json!({ "id": id }))?;
    let v = &data["video"];
    if !v.is_object() {
        return Err(format!("This Picarto video ({id}) was not found"));
    }
    check_restrictions("video", id, v)?;
    let file_name = v["file_name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("Picarto gave no stream file name for this video")?;
    let thumb = v["video_recording_image_url"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("Picarto gave no stream host for this video")?;
    let thumb_url = url::Url::parse(thumb).map_err(|_| "Picarto gave an invalid thumbnail URL for this video")?;
    let host = thumb_url.host_str().ok_or("Picarto gave no stream host for this video")?;
    let hls = format!("https://{host}/stream/hls/{file_name}/index.m3u8");
    Ok(Extracted::Media(Media {
        id: json_id(&v["id"], id),
        title: v["title"]
            .as_str()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .unwrap_or("Picarto video")
            .to_string(),
        uploader: v.pointer("/channel/name").and_then(Value::as_str).map(str::to_string),
        duration: v["duration"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: Some(thumb.to_string()),
        formats: vec![hls_format(&hls)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{Target, matches, target};

    #[test]
    fn hosts() {
        assert!(matches("picarto.tv"));
        assert!(matches("www.picarto.tv"));
        assert!(!matches("ptvintern.picarto.tv"));
        assert!(!matches("example.com"));
    }

    #[test]
    fn targets() {
        assert_eq!(target("https://picarto.tv/Setz"), Some(Target::Live("Setz".into())));
        assert_eq!(target("https://www.picarto.tv/FattyNite/"), Some(Target::Live("FattyNite".into())));
        assert_eq!(target("https://picarto.tv/FattyNite?foo=1"), Some(Target::Live("FattyNite".into())));
        assert_eq!(target("https://picarto.tv/ArtofZod/videos/771008"), Some(Target::Vod("771008".into())));
        assert_eq!(target("https://www.picarto.tv/DrechuArt/profile/videos/400347"), Some(Target::Vod("400347".into())));
        assert_eq!(target("https://picarto.tv/videopopout/400347"), Some(Target::Vod("400347".into())));
        assert_eq!(
            target("https://picarto.tv/videopopout/ArtofZod_2017.12.12.00.13.23.flv"),
            Some(Target::Vod("ArtofZod_2017.12.12.00.13.23.flv".into()))
        );
        assert_eq!(target("https://picarto.tv/"), None);
        assert_eq!(target("https://picarto.tv/explore"), None);
        assert_eq!(target("https://picarto.tv/Login"), None);
        assert_eq!(target("https://picarto.tv/Setz/videos"), None);
        assert_eq!(target("https://picarto.tv/Setz/profile/about"), None);
    }
}
