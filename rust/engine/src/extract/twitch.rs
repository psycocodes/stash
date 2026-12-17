//! Twitch clips and past broadcasts (VODs) through Twitch's public GraphQL endpoint with the
//! web client id, no account. Clips: the `ShareClipRenderStatus` persisted query lists the
//! MP4 renditions, which need the clip's playback token appended. VODs: one query returns the
//! metadata and a playback access token, which opens the HLS master on usher.ttvnw.net
//! (source "chunked" quality, transcodes and audio-only). Live channels: the same token query for the
//! channel opens its live HLS master, which the downloader records until the stream ends.
//!
//! Independent implementation; yt-dlp's `twitch.py` (Unlicense) was read for the client id,
//! the persisted-query hash and the usher parameters. Verified live on 2026-12-15 (live: a public
//! channel's token and live playlist, segments titled "live").

use super::{file_format, hls_format};
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::{Value, json};

pub const NAME: &str = "twitch";

const CLIENT_ID: &str = "ue6666qo983tsx6so1t0vnawi233wa";
const CLIP_QUERY_HASH: &str = "2db6a3b20eabf510bd3cf465ae2408834b59eb6b8af89ca73ab1486cacecfb63";

pub fn matches(host: &str) -> bool {
    matches!(host, "twitch.tv" | "www.twitch.tv" | "m.twitch.tv" | "go.twitch.tv" | "clips.twitch.tv" | "player.twitch.tv")
}

enum Target {
    Clip(String),
    Vod(String),
    Live(String),
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let q = |k: &str| u.query_pairs().find(|(x, _)| x == k).map(|(_, v)| v.into_owned());
    let (host, path) = (u.host_str()?, u.path());
    if host == "player.twitch.tv" {
        return q("video").map(|v| Target::Vod(v.trim_start_matches('v').to_string())).or_else(|| q("clip").map(Target::Clip)).or_else(|| q("channel").map(|c| Target::Live(c.to_ascii_lowercase())));
    }
    if host == "clips.twitch.tv" {
        return q("clip").or_else(|| path.rsplit('/').find(|s| !s.is_empty()).map(str::to_string)).filter(|s| s != "embed").map(Target::Clip);
    }
    if let Some(c) = Regex::new(r"^/(?:[^/]+/)?clip/([^/?#]+)").unwrap().captures(path) {
        return Some(Target::Clip(c[1].to_string()));
    }
    if let Some(c) = Regex::new(r"^/(?:videos|[^/]+/v(?:ideo)?)/v?(\d+)").unwrap().captures(path) {
        return Some(Target::Vod(c[1].to_string()));
    }
    if let Some(v) = q("vodID") {
        return Some(Target::Vod(v));
    }
    // twitch.tv/<channel>: anything else of one segment is a site page, not a channel.
    const PAGES: &[&str] = &["directory", "videos", "settings", "search", "downloads", "jobs", "turbo", "subscriptions", "inventory", "wallet", "drops", "friends", "messages", "store", "p", "login", "signup", "following", "prime", "bits", "embed"];
    let login = Regex::new(r"^/([A-Za-z0-9_]{3,25})/?$").unwrap().captures(path)?[1].to_ascii_lowercase();
    (!PAGES.contains(&login.as_str())).then_some(Target::Live(login))
}

fn gql(http: &Http, body: &Value) -> Result<Value, String> {
    http.post_json("https://gql.twitch.tv/gql", &[("Client-ID", CLIENT_ID)], body)
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match target(url) {
        Some(Target::Clip(slug)) => clip(http, &slug),
        Some(Target::Vod(id)) => vod(http, &id, url),
        Some(Target::Live(login)) => live(http, &login),
        None => Err("Unsupported Twitch link: channels, clips and past broadcasts (/videos/<id>) work".into()),
    }
}

fn clip(http: &Http, slug: &str) -> Result<Extracted, String> {
    let body = json!([{"operationName": "ShareClipRenderStatus", "variables": {"slug": slug},
        "extensions": {"persistedQuery": {"version": 1, "sha256Hash": CLIP_QUERY_HASH}}}]);
    let r = gql(http, &body)?;
    let c = r.pointer("/0/data/clip").filter(|c| c.is_object()).ok_or("This Twitch clip is no longer available")?;
    let (sig, token) = (c.pointer("/playbackAccessToken/signature").and_then(Value::as_str).unwrap_or(""), c.pointer("/playbackAccessToken/value").and_then(Value::as_str).unwrap_or(""));
    let auth = format!("sig={}&token={}", enc(sig), enc(token));
    let mut formats: Vec<Format> = Vec::new();
    for (i, asset) in c["assets"].as_array().into_iter().flatten().enumerate() {
        for q in asset["videoQualities"].as_array().into_iter().flatten() {
            let Some(src) = q["sourceURL"].as_str() else { continue };
            let quality = q["quality"].as_str().unwrap_or("");
            let sep = if src.contains('?') { '&' } else { '?' };
            let mut f = file_format(&format!("{}{quality}", if i == 0 { "" } else { "portrait-" }), &format!("{src}{sep}{auth}"), "mp4");
            f.vcodec = Some("avc1".into());
            f.acodec = Some("mp4a".into());
            f.height = quality.parse().ok();
            f.fps = q["frameRate"].as_f64().map(|x| x.round() as u32);
            f.preferred = i == 0; // the portrait crop only if nothing else exists
            formats.push(f);
        }
    }
    if formats.iter().any(|f| f.preferred) {
        formats.retain(|f| f.preferred);
    }
    if formats.is_empty() {
        return Err("This Twitch clip has no playable rendition".into());
    }
    Ok(Extracted::Media(Media {
        id: c["id"].as_str().unwrap_or(slug).to_string(),
        title: c["title"].as_str().unwrap_or(slug).to_string(),
        uploader: c.pointer("/broadcaster/displayName").and_then(Value::as_str).map(str::to_string),
        duration: c["durationSeconds"].as_u64(),
        extractor: NAME.into(),
        webpage_url: format!("https://clips.twitch.tv/{slug}"),
        thumbnail: c["thumbnailURL"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn vod(http: &Http, id: &str, url: &str) -> Result<Extracted, String> {
    let query = format!(
        r#"{{ video(id: "{id}") {{ title lengthSeconds previewThumbnailURL owner {{ displayName }} }}
            videoPlaybackAccessToken(id: "{id}", params: {{ platform: "web", playerBackend: "mediaplayer", playerType: "site" }}) {{ value signature }} }}"#
    );
    let r = gql(http, &json!({ "query": query }))?;
    let v = r.pointer("/data/video").filter(|v| v.is_object()).ok_or("This Twitch video does not exist or was deleted")?;
    let tok = &r["data"]["videoPlaybackAccessToken"];
    let (value, sig) = (tok["value"].as_str().ok_or("Twitch gave no playback token")?, tok["signature"].as_str().unwrap_or(""));
    let master = format!(
        "https://usher.ttvnw.net/vod/{id}.m3u8?allow_source=true&allow_audio_only=true&allow_spectre=true&platform=web&player=twitchweb&supported_codecs=h264&playlist_include_framerate=true&p={}&sig={}&token={}",
        std::process::id() % 9_000_000 + 1_000_000,
        enc(sig),
        enc(value)
    );
    let check = http.get(&master, &[])?;
    if check.status == 403 {
        return Err("This Twitch broadcast is for subscribers only".into());
    }
    if check.status >= 400 || !check.body.contains("#EXTM3U") {
        return Err(format!("Twitch refused the video playlist (HTTP {})", check.status));
    }
    Ok(Extracted::Media(Media {
        id: format!("v{id}"),
        title: v["title"].as_str().unwrap_or("Twitch video").to_string(),
        uploader: v.pointer("/owner/displayName").and_then(Value::as_str).map(str::to_string),
        duration: v["lengthSeconds"].as_u64(),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: v["previewThumbnailURL"].as_str().map(str::to_string),
        formats: vec![hls_format(&master)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn live(http: &Http, login: &str) -> Result<Extracted, String> {
    let query = format!(
        r#"{{ user(login: "{login}") {{ displayName stream {{ id title previewImageURL(width: 1280, height: 720) }} }}
            streamPlaybackAccessToken(channelName: "{login}", params: {{ platform: "web", playerBackend: "mediaplayer", playerType: "site" }}) {{ value signature }} }}"#
    );
    let r = gql(http, &json!({ "query": query }))?;
    let u = r.pointer("/data/user").filter(|u| u.is_object()).ok_or("This Twitch channel does not exist")?;
    let name = u["displayName"].as_str().unwrap_or(login);
    let s = u.get("stream").filter(|s| s.is_object()).ok_or_else(|| format!("{name} is not live on Twitch right now"))?;
    let tok = &r["data"]["streamPlaybackAccessToken"];
    let (value, sig) = (tok["value"].as_str().ok_or("Twitch gave no playback token")?, tok["signature"].as_str().unwrap_or(""));
    let master = format!(
        "https://usher.ttvnw.net/api/channel/hls/{login}.m3u8?allow_source=true&allow_audio_only=true&platform=web&player=twitchweb&supported_codecs=h264&playlist_include_framerate=true&p={}&sig={}&token={}",
        std::process::id() % 9_000_000 + 1_000_000,
        enc(sig),
        enc(value)
    );
    Ok(Extracted::Media(Media {
        id: s["id"].as_str().unwrap_or(login).to_string(),
        title: s["title"].as_str().filter(|t| !t.is_empty()).map_or_else(|| format!("{name} live"), str::to_string),
        uploader: Some(name.to_string()),
        duration: None,
        extractor: NAME.into(),
        webpage_url: format!("https://www.twitch.tv/{login}"),
        thumbnail: s["previewImageURL"].as_str().map(str::to_string),
        formats: vec![hls_format(&master)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::{Target, target};

    fn t(u: &str) -> Option<String> {
        target(u).map(|t| match t {
            Target::Clip(s) => format!("clip:{s}"),
            Target::Vod(s) => format!("vod:{s}"),
            Target::Live(s) => format!("live:{s}"),
        })
    }

    #[test]
    fn targets() {
        assert_eq!(t("https://clips.twitch.tv/FaintLightGullWholeWheat").as_deref(), Some("clip:FaintLightGullWholeWheat"));
        assert_eq!(t("https://clips.twitch.tv/embed?clip=Slug1&parent=x").as_deref(), Some("clip:Slug1"));
        assert_eq!(t("https://www.twitch.tv/rossbroadcast/clip/ConfidentBraveHumanChefFrank").as_deref(), Some("clip:ConfidentBraveHumanChefFrank"));
        assert_eq!(t("https://m.twitch.tv/clip/FaintLightGullWholeWheat").as_deref(), Some("clip:FaintLightGullWholeWheat"));
        assert_eq!(t("https://www.twitch.tv/videos/2928653119").as_deref(), Some("vod:2928653119"));
        assert_eq!(t("http://www.twitch.tv/riotgames/v/6528877?t=5m10s").as_deref(), Some("vod:6528877"));
        assert_eq!(t("http://player.twitch.tv/?t=5m10s&video=v6528877").as_deref(), Some("vod:6528877"));
        assert_eq!(t("https://www.twitch.tv/RiotGames").as_deref(), Some("live:riotgames"));
        assert_eq!(t("https://player.twitch.tv/?channel=shroud&parent=x").as_deref(), Some("live:shroud"));
        assert_eq!(t("https://www.twitch.tv/directory"), None);
        assert_eq!(t("https://www.twitch.tv/riotgames/schedule"), None);
    }
}
