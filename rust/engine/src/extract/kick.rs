//! Kick past broadcasts (VODs) and clips through Kick's public web API. VODs: a playback
//! session (`web.kick.com/api/v1/stream/<id>/playback`) gives the HLS manifest; metadata comes
//! from the channel's video list. Clips: `kick.com/api/v2/clips/<id>`. Live channels:
//! `kick.com/api/v2/channels/<slug>` gives the live HLS `playback_url`, which the downloader records.
//!
//! Independent implementation; yt-dlp's `kick.py` (Unlicense) was read for the endpoints.
//! yt-dlp needs browser impersonation there; from this network plain requests with browser
//! headers were enough on 2026-12-15, which is when this was verified live (a live channel included).

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Media, Options};
use regex::Regex;
use serde_json::Value;

pub const NAME: &str = "kick";

const JSON: (&str, &str) = ("Accept", "application/json");

pub fn matches(host: &str) -> bool {
    matches!(host, "kick.com" | "www.kick.com")
}

#[derive(Debug, PartialEq)]
enum Target {
    Vod(String),
    Clip(String),
    Live(String),
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    if let Some((_, c)) = u.query_pairs().find(|(k, _)| k == "clip") {
        return Some(Target::Clip(c.into_owned()));
    }
    let re = Regex::new(r"^/(?:[\w-]+/videos|video)/([\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12})|^/[\w-]+/clips/(clip_[\w-]+)").unwrap();
    let Some(c) = re.captures(u.path()) else {
        // kick.com/<channel>
        let slug = Regex::new(r"^/([\w-]{2,25})/?$").unwrap().captures(u.path())?[1].to_ascii_lowercase();
        const PAGES: &[&str] = &["categories", "category", "browse", "following", "search", "video", "videos", "clips", "terms-of-service", "privacy-policy", "community-guidelines", "dmca-policy"];
        return (!PAGES.contains(&slug.as_str())).then_some(Target::Live(slug));
    };
    c.get(1).map(|v| Target::Vod(v.as_str().into())).or_else(|| c.get(2).map(|v| Target::Clip(v.as_str().into())))
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match target(url).ok_or("Unsupported Kick link: channels, past broadcasts (/<channel>/videos/<id>) and clips work")? {
        Target::Vod(id) => vod(http, &id),
        Target::Clip(id) => clip(http, &id),
        Target::Live(slug) => live(http, &slug),
    }
}

fn live(http: &Http, slug: &str) -> Result<Extracted, String> {
    let page = http.get(&format!("https://kick.com/api/v2/channels/{slug}"), &[JSON])?;
    if page.status == 404 {
        return Err("This Kick channel does not exist".into());
    }
    let c: Value = serde_json::from_str(&page.body).map_err(|_| format!("Kick answered HTTP {} without data", page.status))?;
    let name = c.pointer("/user/username").and_then(Value::as_str).unwrap_or(slug);
    let ls = c.get("livestream").filter(|l| l.is_object()).ok_or_else(|| format!("{name} is not live on Kick right now"))?;
    let src = c["playback_url"].as_str().filter(|u| u.starts_with("http")).ok_or("Kick gave no live stream for this channel")?;
    let id = ls["id"].as_u64().map_or_else(|| slug.to_string(), |i| i.to_string());
    let meta = serde_json::json!({ "title": ls["session_title"], "channel": { "username": name } });
    Ok(media(&id, &meta, None, src, &format!("https://kick.com/{slug}"), ls.pointer("/thumbnail/url")))
}

fn vod(http: &Http, id: &str) -> Result<Extracted, String> {
    let body = r#"{"video_player":{"player":{}},"video_session":{},"user_session":{"non_personalised_ads":true}}"#;
    let page = http.post(&format!("https://web.kick.com/api/v1/stream/{id}/playback"), &[JSON, ("Content-Type", "application/json")], body)?;
    let p: Value = serde_json::from_str(&page.body).map_err(|_| format!("Kick answered HTTP {} without data", page.status))?;
    if let Some(d) = p["data"].as_object() {
        let why = [d.get("type"), d.get("details")].into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(": ");
        return Err(format!("Kick refused this video: {}", if why.is_empty() { "unknown error" } else { &why }));
    }
    let master = p.pointer("/playback_url/vod").and_then(Value::as_str).filter(|u| !u.is_empty());
    // Title, duration and status are only in the channel's video list.
    let creator = p.pointer("/video_session/creator_id").and_then(Value::as_str);
    let meta = creator
        .and_then(|c| http.get_json(&format!("https://web.kick.com/api/v1/channels/{c}/videos"), &[JSON]).ok())
        .and_then(|v| v["data"].as_array()?.iter().find(|x| x["id"] == id).cloned())
        .unwrap_or(Value::Null);
    let Some(master) = master else {
        return Err(if meta["status"] == "sub_only" { "This Kick video is for channel subscribers only" } else { "Kick gave no stream for this video" }.into());
    };
    Ok(media(id, &meta, meta["duration"].as_u64(), master, &format!("https://kick.com/video/{id}"), meta.pointer("/thumbnail/src")))
}

fn clip(http: &Http, id: &str) -> Result<Extracted, String> {
    let page = http.get(&format!("https://kick.com/api/v2/clips/{id}"), &[JSON])?;
    let r: Value = serde_json::from_str(&page.body).map_err(|_| format!("Kick answered HTTP {} without data", page.status))?;
    if let Some(msg) = r["message"].as_str().filter(|m| !m.is_empty()) {
        return Err(format!("Kick says: {msg}"));
    }
    let c = &r["clip"];
    let src = ["playback_url", "clip_url", "video_url"].iter().find_map(|k| c[*k].as_str().filter(|u| u.starts_with("http"))).ok_or("Kick gave no source for this clip")?;
    let page_url = format!("https://kick.com/{}/clips/{id}", c.pointer("/channel/slug").and_then(Value::as_str).unwrap_or("_"));
    let mut m = media(id, c, c["duration"].as_u64(), src, &page_url, c.get("thumbnail_url"));
    if !src.contains(".m3u8") {
        if let Extracted::Media(m) = &mut m {
            m.formats = vec![super::file_format("mp4", src, "mp4")];
        }
    }
    Ok(m)
}

fn media(id: &str, d: &Value, duration: Option<u64>, src: &str, page_url: &str, thumb: Option<&Value>) -> Extracted {
    Extracted::Media(Media {
        id: id.into(),
        title: d["title"].as_str().map(str::trim).filter(|t| !t.is_empty()).unwrap_or(id).to_string(),
        uploader: d.pointer("/channel/username").and_then(Value::as_str).map(str::to_string),
        duration,
        extractor: NAME.into(),
        webpage_url: page_url.into(),
        thumbnail: thumb.and_then(Value::as_str).map(str::to_string),
        formats: vec![hls_format(src)],
        subtitles: vec![],
        filename: None, live: false,
    })
}

#[cfg(test)]
mod tests {
    use super::{target, Target};

    #[test]
    fn targets() {
        assert_eq!(target("https://kick.com/xqc/videos/01a0251f-ef48-702d-9289-d66922da0e84"), Some(Target::Vod("01a0251f-ef48-702d-9289-d66922da0e84".into())));
        assert_eq!(target("https://kick.com/video/01a0251f-ef48-702d-9289-d66922da0e84"), Some(Target::Vod("01a0251f-ef48-702d-9289-d66922da0e84".into())));
        assert_eq!(target("https://kick.com/spreen/clips/clip_01J8RGZRKHXHXXKJEHGRM932A5"), Some(Target::Clip("clip_01J8RGZRKHXHXXKJEHGRM932A5".into())));
        assert_eq!(target("https://kick.com/mxddy?clip=clip_01GYXVB5Y8PWAPWCWMSBCFB05X"), Some(Target::Clip("clip_01GYXVB5Y8PWAPWCWMSBCFB05X".into())));
        assert_eq!(target("https://kick.com/xQc"), Some(Target::Live("xqc".into())));
        assert_eq!(target("https://kick.com/categories"), None);
        assert_eq!(target("https://kick.com/xqc/about"), None);
    }
}
