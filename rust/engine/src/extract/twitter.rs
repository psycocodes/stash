//! X / Twitter public posts without login: the web GraphQL API with a guest token, falling back
//! to the public syndication endpoint.
//!
//! Independent implementation; yt-dlp's `twitter.py` (Unlicense) was read for the endpoints and
//! token formula. Syndication verified live 2026-12-15; it returned 403 to every request on
//! 2026-12-19, when GraphQL was verified live instead. Protected, NSFW-gated and some broadcast
//! posts need login, which v1 does not offer.

use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol};
use regex::Regex;
use serde_json::Value;
use std::sync::{LazyLock, Mutex};

pub const NAME: &str = "x";

static DIMENSIONS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/(\d+)x(\d+)/").unwrap());

pub fn matches(host: &str) -> bool {
    let h = host.trim_start_matches("www.").trim_start_matches("mobile.").trim_start_matches("m.");
    matches!(h, "x.com" | "twitter.com" | "fxtwitter.com" | "vxtwitter.com" | "fixupx.com")
}

/// `(status id, 1-based media index)` from a post URL.
pub fn status_id(url: &str) -> Option<(String, Option<usize>)> {
    let re = Regex::new(r"/status(?:es)?/(\d+)(?:/(?:video|photo)/(\d+))?").unwrap();
    let c = re.captures(url)?;
    Some((c[1].to_string(), c.get(2).and_then(|m| m.as_str().parse().ok())))
}

/// `((id / 1e15) * PI).toString(36).replace(/(0+|\.)/g, '')`, as computed by the X web embed.
pub fn syndication_token(id: &str) -> String {
    let x = id.parse::<f64>().unwrap_or(0.0) / 1e15 * std::f64::consts::PI;
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let (mut ip, mut fp) = (x.trunc() as u64, x.fract());
    let mut int = Vec::new();
    while ip > 0 {
        int.push(D[(ip % 36) as usize]);
        ip /= 36;
    }
    int.reverse();
    let mut s = String::from_utf8(int).unwrap();
    for _ in 0..11 {
        fp *= 36.0;
        let d = fp.trunc() as usize;
        s.push(D[d.min(35)] as char);
        fp -= d as f64;
    }
    s.replace('0', "")
}

/// X's public web-app bearer token, the same one x.com's own scripts send before sign-in.
const BEARER: &str = "Bearer AAAAAAAAAAAAAAAAAAAAANRILgAAAAAAnNwIzUejRCOuH5E6I8xnZz4puTs%3D1Zv7ttfk8LF81IUq16cHjhLTvJu4FA33AGWWjCpTnA";
/// GraphQL operation id of `TweetResultByRestId`; X rotates these, so a 404 here means update it.
const TWEET_QUERY: &str = "https://api.x.com/graphql/Xl5pC_lBk_gcO2ItU39DQw/TweetResultByRestId";
const FEATURES: &str = r#"{"creator_subscriptions_tweet_preview_api_enabled":true,"tweetypie_unmention_optimization_enabled":true,"responsive_web_edit_tweet_api_enabled":true,"graphql_is_translatable_rweb_tweet_is_translatable_enabled":true,"view_counts_everywhere_api_enabled":true,"longform_notetweets_consumption_enabled":true,"responsive_web_twitter_article_tweet_consumption_enabled":false,"tweet_awards_web_tipping_enabled":false,"freedom_of_speech_not_reach_fetch_enabled":true,"standardized_nudges_misinfo":true,"tweet_with_visibility_results_prefer_gql_limited_actions_policy_enabled":true,"longform_notetweets_rich_text_read_enabled":true,"longform_notetweets_inline_media_enabled":true,"responsive_web_graphql_exclude_directive_enabled":true,"verified_phone_label_enabled":false,"responsive_web_media_download_video_enabled":false,"responsive_web_graphql_skip_user_profile_image_extensions_enabled":false,"responsive_web_graphql_timeline_navigation_enabled":true,"responsive_web_enhance_cards_enabled":false}"#;

/// Guest token for the GraphQL API, reused for the process; a rejected one is replaced once.
static GUEST: Mutex<Option<String>> = Mutex::new(None);

/// The post as a syndication-shaped object (`user`, `text`, `mediaDetails`, `quoted_tweet`).
/// GraphQL with a guest token comes first: since 2026-12 the syndication endpoint answers 403
/// to every anonymous client we tried. Syndication stays as the fallback in case that reverses.
fn fetch(http: &Http, id: &str) -> Result<Value, String> {
    let graphql_err = match graphql(http, id) {
        Ok(v) => return Ok(v),
        Err(e) => e,
    };
    let token = syndication_token(id);
    http.get_json(&format!("https://cdn.syndication.twimg.com/tweet-result?id={id}&token={token}&lang=en"), &[("User-Agent", "Googlebot")])
        .map_err(|e| format!("X refused the post (GraphQL: {graphql_err}; syndication: {e})"))
}

fn guest_token(http: &Http) -> Result<String, String> {
    let page = http.post("https://api.x.com/1.1/guest/activate.json", &[("Authorization", BEARER)], "")?;
    if page.status >= 400 {
        return Err(format!("HTTP {} getting a guest token", page.status));
    }
    serde_json::from_str::<Value>(&page.body).ok().and_then(|v| v["guest_token"].as_str().map(str::to_string)).ok_or_else(|| "no guest token in X's answer".into())
}

fn graphql(http: &Http, id: &str) -> Result<Value, String> {
    let variables = serde_json::json!({"tweetId": id, "withCommunity": false, "includePromotedContent": false, "withVoice": false}).to_string();
    let url = url::Url::parse_with_params(TWEET_QUERY, [("variables", variables.as_str()), ("features", FEATURES)]).map_err(|e| e.to_string())?;
    for fresh in [false, true] {
        let cached = GUEST.lock().unwrap().clone();
        let token = match cached {
            Some(t) if !fresh => t,
            _ => {
                let t = guest_token(http)?;
                *GUEST.lock().unwrap() = Some(t.clone());
                t
            }
        };
        let page = http.get(url.as_str(), &[("Authorization", BEARER), ("x-guest-token", token.as_str())])?;
        // An expired or rate-limited guest token: get a new one and try once more.
        if matches!(page.status, 401 | 403 | 429) && !fresh {
            continue;
        }
        if page.status >= 400 {
            return Err(format!("HTTP {}", page.status));
        }
        let v: Value = serde_json::from_str(&page.body).map_err(|e| format!("invalid JSON: {e}"))?;
        return Ok(from_graphql(&v["data"]["tweetResult"]["result"]));
    }
    unreachable!("the second pass always returns")
}

/// Map a GraphQL tweet result to the syndication fields `extract` reads. An unavailable post
/// (tombstone, missing result) becomes `{}`, which `extract` reports as deleted or protected.
fn from_graphql(r: &Value) -> Value {
    // Posts with visibility limits wrap the tweet one level deeper.
    let r = if r["__typename"] == "TweetWithVisibilityResults" { &r["tweet"] } else { r };
    let Some(legacy) = r.get("legacy") else { return serde_json::json!({}) };
    let user = r.pointer("/core/user_results/result");
    let screen_name = user.and_then(|u| u.pointer("/core/screen_name").or_else(|| u.pointer("/legacy/screen_name"))).cloned().unwrap_or(Value::Null);
    let mut out = serde_json::json!({
        "user": {"screen_name": screen_name},
        "text": legacy["full_text"],
        "mediaDetails": legacy.pointer("/extended_entities/media").cloned().unwrap_or_else(|| serde_json::json!([])),
    });
    if let Some(q) = r.pointer("/quoted_status_result/result") {
        let q = from_graphql(q);
        if q.get("mediaDetails").is_some() {
            out["quoted_tweet"] = q;
        }
    }
    out
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    let (id, index) = status_id(url).ok_or("Unsupported X link: expected a post (…/status/<id>) URL")?;
    let data = fetch(http, &id)?;
    if data.as_object().is_none_or(|o| o.is_empty()) {
        return Err("X returned no data: the post may be deleted, protected or age-restricted (login is v2)".into());
    }
    let user = data.pointer("/user/screen_name").and_then(Value::as_str).unwrap_or("x").to_string();
    let text = data["text"].as_str().unwrap_or("").to_string();
    let mut details: Vec<&Value> = data["mediaDetails"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    if details.is_empty() {
        if let Some(q) = data.pointer("/quoted_tweet/mediaDetails").and_then(Value::as_array) {
            details = q.iter().collect();
        }
    }
    if details.is_empty() {
        return Err("This X post has no downloadable media".into());
    }
    if index.is_none() && details.len() > 1 {
        let entries = (1..=details.len())
            .map(|i| PlaylistEntry { url: format!("https://x.com/{user}/status/{id}/video/{i}"), title: None })
            .collect();
        return Ok(Extracted::Playlist(Playlist { id: id.clone(), title: format!("{user} - {id}"), extractor: NAME.into(), entries }));
    }
    let n = index.unwrap_or(1);
    let d = details.get(n - 1).ok_or_else(|| format!("This X post has no media item {n}"))?;
    let mut formats = Vec::new();
    match d["type"].as_str() {
        Some("video") | Some("animated_gif") => {
            for v in d.pointer("/video_info/variants").and_then(Value::as_array).into_iter().flatten() {
                let (Some(u), Some(ct)) = (v["url"].as_str(), v["content_type"].as_str()) else { continue };
                let hls = ct.contains("mpegURL") || u.contains(".m3u8");
                let height = DIMENSIONS.captures(u).and_then(|c| c[2].parse().ok());
                formats.push(Format {
                    id: if hls { "hls".into() } else { format!("mp4-{}", v["bitrate"].as_u64().unwrap_or(0)) },
                    url: u.to_string(),
                    protocol: if hls { Protocol::Hls } else { Protocol::Https },
                    ext: "mp4".into(),
                    vcodec: Some("avc1".into()),
                    acodec: if d["type"] == "animated_gif" { None } else { Some("mp4a".into()) },
                    height,
                    fps: None,
                    bitrate: v["bitrate"].as_u64(),
                    filesize: None,
                    language: None,
                    preferred: true,
                    headers: vec![],
                });
            }
        }
        _ => {
            let u = d["media_url_https"].as_str().ok_or("X photo has no URL")?;
            let ext = u.rsplit('.').next().unwrap_or("jpg").to_string();
            formats.push(Format {
                id: "photo".into(),
                url: format!("{u}?name=orig"),
                protocol: Protocol::Https,
                ext,
                vcodec: None,
                acodec: None,
                height: d.pointer("/original_info/height").and_then(Value::as_u64).map(|h| h as u32),
                fps: None,
                bitrate: None,
                filesize: None,
                language: None,
                preferred: true,
                headers: vec![],
            });
        }
    }
    let title: String = text.split_whitespace().filter(|w| !w.starts_with("https://t.co/")).collect::<Vec<_>>().join(" ");
    let title = if title.is_empty() { format!("{user} {id}") } else { format!("{user} - {}", title.chars().take(80).collect::<String>()) };
    Ok(Extracted::Media(Media {
        id: if n > 1 { format!("{id}_{n}") } else { id.clone() },
        title,
        uploader: Some(user),
        duration: d.pointer("/video_info/duration_millis").and_then(Value::as_u64).map(|ms| ms / 1000),
        extractor: NAME.into(),
        webpage_url: url.to_string(),
        thumbnail: d["media_url_https"].as_str().map(str::to_string),
        formats,
        subtitles: vec![],
        filename: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_token() {
        assert_eq!(status_id("https://x.com/a/status/1790637656616943991?s=20"), Some(("1790637656616943991".into(), None)));
        assert_eq!(status_id("https://twitter.com/a/status/12/video/2"), Some(("12".into(), Some(2))));
        // Prefix matches the browser's Number.toString(36); the server accepted this token live.
        assert!(syndication_token("1790637656616943991").starts_with("4c9gcitu1v"));
    }

    #[test]
    fn graphql_maps_to_syndication_shape() {
        // Trimmed from a live TweetResultByRestId answer on 2026-12-19, plus a visibility wrapper.
        let media = serde_json::json!([{"type": "video", "media_url_https": "https://pbs.twimg.com/t.jpg",
            "original_info": {"height": 1024}, "video_info": {"duration_millis": 9000,
            "variants": [{"content_type": "video/mp4", "bitrate": 2176000, "url": "https://video.twimg.com/v/576x1024/a.mp4"}]}}]);
        let tweet = serde_json::json!({"__typename": "Tweet",
            "core": {"user_results": {"result": {"core": {"screen_name": "chiikawa_fans1"}}}},
            "legacy": {"full_text": "hi https://t.co/x", "extended_entities": {"media": media}},
            "quoted_status_result": {"result": {"__typename": "Tweet", "core": {"user_results": {"result": {"legacy": {"screen_name": "q"}}}}, "legacy": {"full_text": "q"}}}});
        let wrapped = serde_json::json!({"__typename": "TweetWithVisibilityResults", "tweet": tweet});
        for r in [&tweet, &wrapped] {
            let s = from_graphql(r);
            assert_eq!(s.pointer("/user/screen_name").and_then(Value::as_str), Some("chiikawa_fans1"));
            assert_eq!(s["text"], "hi https://t.co/x");
            assert_eq!(s["mediaDetails"], media);
            assert_eq!(s.pointer("/quoted_tweet/user/screen_name").and_then(Value::as_str), Some("q"));
        }
        // A tombstone or missing post maps to {}, which `extract` reports as unavailable.
        assert_eq!(from_graphql(&serde_json::json!({"__typename": "TweetTombstone"})), serde_json::json!({}));
        assert_eq!(from_graphql(&Value::Null), serde_json::json!({}));
    }
}
