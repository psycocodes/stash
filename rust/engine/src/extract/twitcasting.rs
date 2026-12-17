//! TwitCasting live channels (`twitcasting.tv/<user>`) and recorded movies
//! (`twitcasting.tv/<user>/movie/<id>`, `/twplayer/<id>`).
//!
//! Live channels query `streamserver.php?target=<user>&mode=client&player=pc_web` and pick the
//! highest plain HLS entry under `tc-hls.streams` (`high`, `medium`, `low`; ignoring `llfmp4` and
//! `webrtc` WebSocket streams), returning `Media` with `duration: None` so the engine records
//! from the live edge until `#EXT-X-ENDLIST`, stall, or Ctrl-C. Recorded movies parse the page's
//! `data-movie-playlist` JSON (or `data-movie-url` fallback) for the VOD HLS master. Both live and
//! VOD playlists require `Origin: https://twitcasting.tv` and `Referer: https://twitcasting.tv/`.
//!
//! Password-protected, member-only (group), login-required and age-gated streams fail with a clear
//! error; no sign-in or password bypass is attempted. Offline users fail with "not live right now".
//!
//! Independent implementation; yt-dlp's `twitcasting.py` (Unlicense) was read for the
//! `streamserver.php` query parameters, `data-movie-playlist` reversed-base64 fallback, and live
//! page markers. Verified live on 2026-12-15:
//! - Live channels `sanji252525`, `c:sudokuencyclopedia`, and `zzz_dmsk`:
//!   `streamserver.php?target=<user>&mode=client&player=pc_web` returned `movie.live: true` and
//!   `tc-hls.streams` (`high`/`medium`/`low`), whose `media.m3u8` answered 200 `#EXTM3U` (fMP4).
//!   Without `player=pc_web`, `tc-hls` was omitted; `/<user>/metastream.m3u8` answered 404 on both
//!   `sanji252525` and `zzz_dmsk`; `dvr.hls` answered 403 Forbidden on `sanji252525`.
//! - Public recorded movie `nyan56see/movie/844103495`: `data-movie-playlist` gave a `dl193248`
//!   `master.m3u8` (answered 400 Bad Request without `Origin`/`Referer`, and 200 `#EXTM3U` VOD
//!   master + child `media.m3u8` with them).
//! - Offline user `c:unusedlive` answered `data-is-onlive="false"` and `movie.live: false`;
//!   password-protected movie `mttbernardini/movie/3689740` showed `<form method="POST">` with
//!   `name="password"`; `loft_heaven/movie/685979292` showed `Login required to watch`;
//!   `nyan56see/movie/844103466` showed `This video is not published`.
//! - UNVERIFIED: live member-only (group) and age-gated error overlays were not encountered live,
//!   and the reversed-base64 `data-movie-playlist` encoding was not seen on current pages.

use super::hls_format;
use crate::http::Http;
use crate::model::{Extracted, Format, Media, Options};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;
use ytdlp_utils::{clean_html, parse_duration, unescape_html};

pub const NAME: &str = "twitcasting";

const ORIGIN: &str = "https://twitcasting.tv";
const REFERER: &str = "https://twitcasting.tv/";

static PASSWORD_FORM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<form\b[^>]*method=["']?POST["']?[^>]*>.*?<input\b[^>]*name=["']password["']"#).unwrap());
static EMPTY_MSG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)class=["'][^"']*\btw-player-empty-message\b[^"']*["'][^>]*>(.*?)</div>"#).unwrap());
static EMPTY_STATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)class=["'][^"']*\btw-empty-state-text\b[^"']*["'][^>]*>(.*?)</span>"#).unwrap());
static MOVIE_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<[^>]+\bid=["']movietitle["'][^>]*>(.*?)</[a-z0-9]+>"#).unwrap());
static DURATION_TIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)class=["'][^"']*\btw-player-duration-time\b[^"']*["'][^>]*>(.*?)</[a-z0-9]+>"#).unwrap());
static DATA_PLAYLIST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"data-movie-playlist=(?:'([^']*)'|"([^"]*)")"#).unwrap());
static DATA_MOVIE_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"data-movie-url=(?:'([^']*)'|"([^"]*)")"#).unwrap());
static BROADCASTER_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"data-broadcaster-name=(?:'([^']*)'|"([^"]*)")"#).unwrap());

const PAGES: &[&str] = &[
    "about",
    "api",
    "apps",
    "broadcaster",
    "css",
    "help",
    "img",
    "js",
    "login",
    "logout",
    "notify",
    "privacy",
    "promo",
    "ranking",
    "register",
    "search",
    "settings",
    "shop",
    "support",
    "terms",
];

pub fn matches(host: &str) -> bool {
    host == "twitcasting.tv"
        || host
            .strip_suffix(".twitcasting.tv")
            .is_some_and(|sub| matches!(sub, "www" | "m" | "ssl") || (sub.len() == 2 && sub.bytes().all(|b| b.is_ascii_lowercase())))
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Live(String),
    Movie { user: String, id: String },
}

fn valid_user(user: &str) -> bool {
    !user.is_empty()
        && !user.contains('.')
        && !PAGES.contains(&user.to_ascii_lowercase().as_str())
        && user.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b':'))
}

fn target(url: &str) -> Option<Target> {
    let u = url::Url::parse(url).ok()?;
    let segs: Vec<&str> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        [raw_user, "movie" | "twplayer", id] if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => {
            let user = raw_user.replace("%3A", ":").replace("%3a", ":");
            valid_user(&user).then(|| Target::Movie { user, id: (*id).to_string() })
        }
        [raw_user] => {
            let user = raw_user.replace("%3A", ":").replace("%3a", ":");
            valid_user(&user).then_some(Target::Live(user))
        }
        _ => None,
    }
}

pub fn extract(http: &Http, url: &str, _opts: &Options) -> Result<Extracted, String> {
    match target(url).ok_or("Unsupported TwitCasting link: expected a live channel (twitcasting.tv/<user>) or movie (twitcasting.tv/<user>/movie/<id>)")? {
        Target::Live(user) => live(http, &user),
        Target::Movie { user, id } => movie(http, &user, &id),
    }
}

fn twitcasting_hls(url: &str) -> Format {
    let mut f = hls_format(url);
    f.headers.push(("Origin".into(), ORIGIN.into()));
    f.headers.push(("Referer".into(), REFERER.into()));
    f
}

fn classify_gate(raw_msg: &str) -> String {
    let msg = clean_html(raw_msg);
    let lower = msg.to_ascii_lowercase();
    if lower.contains("password") || lower.contains("secret word") || msg.contains("合言葉") {
        "This TwitCasting stream is password-protected; password-protected streams are not supported".into()
    } else if lower.contains("age") || lower.contains("18") || lower.contains("adult") || lower.contains("mature") || msg.contains("年齢") {
        "This TwitCasting stream is age-gated; age-restricted content is not supported".into()
    } else if lower.contains("member") || lower.contains("group") || lower.contains("community") || msg.contains("グループ") || msg.contains("メンバー") || msg.contains("コミュニティ") {
        "This TwitCasting stream is member-only (group cast); only public streams are supported".into()
    } else if lower.contains("login") || msg.contains("ログイン") {
        "This TwitCasting video requires sign-in (it may be member-only or restricted); only public streams are supported".into()
    } else if !msg.is_empty() {
        format!("TwitCasting says: {msg}")
    } else {
        "This TwitCasting video is not available".into()
    }
}

fn check_gates(html: &str) -> Result<(), String> {
    if PASSWORD_FORM.is_match(html) || html.contains("tw-player-page-lock-empty-state") {
        return Err("This TwitCasting video is password-protected; password-protected streams are not supported".into());
    }
    if let Some(c) = EMPTY_MSG.captures(html) {
        let msg = clean_html(&c[1]);
        if !msg.is_empty() {
            return Err(classify_gate(&msg));
        }
    }
    if let Some(c) = EMPTY_STATE.captures(html) {
        let msg = clean_html(&c[1]);
        if !msg.is_empty() {
            return Err(classify_gate(&msg));
        }
    }
    Ok(())
}

fn is_onlive_html(html: &str) -> bool {
    html.contains("data-is-onlive=\"true\"") || html.contains("data-live-type=\"live\"") || html.contains("data-status=\"online\"")
}

fn meta_content(html: &str, prop: &str) -> Option<String> {
    let escaped = regex::escape(prop);
    let p1 = format!(r#"(?is)<meta\b[^>]*\b(?:property|name)=["']{escaped}["'][^>]*\bcontent=(?:'([^']*)'|"([^"]*)")"#);
    let p2 = format!(r#"(?is)<meta\b[^>]*\bcontent=(?:'([^']*)'|"([^"]*)")[^>]*\b(?:property|name)=["']{escaped}["']"#);
    let cap = Regex::new(&p1).ok()?.captures(html).or_else(|| Regex::new(&p2).ok()?.captures(html))?;
    let raw = cap.get(1).or_else(|| cap.get(2))?.as_str();
    let s = unescape_html(raw).trim().to_string();
    (!s.is_empty()).then_some(s)
}

fn normalize_url(u: &str) -> String {
    if u.starts_with("//") { format!("https:{u}") } else { u.to_string() }
}

fn page_title(html: &str, fallback: &str) -> String {
    MOVIE_TITLE
        .captures(html)
        .map(|c| clean_html(&c[1]))
        .filter(|s| !s.is_empty())
        .or_else(|| meta_content(html, "og:title"))
        .or_else(|| meta_content(html, "twitter:title"))
        .unwrap_or_else(|| fallback.to_string())
}

fn page_uploader(html: &str, user: &str) -> Option<String> {
    BROADCASTER_NAME
        .captures(html)
        .and_then(|c| c.get(1).or_else(|| c.get(2)))
        .map(|m| unescape_html(m.as_str()).trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| Some(user.to_string()))
}

fn pick_live_hls(ss: &Value) -> Option<String> {
    let streams = ss.pointer("/tc-hls/streams")?.as_object()?;
    for key in ["high", "medium", "low"] {
        if let Some(u) = streams.get(key).and_then(Value::as_str).filter(|u| u.starts_with("http")) {
            return Some(u.to_string());
        }
    }
    streams
        .values()
        .find_map(|v| v.as_str().filter(|u| u.starts_with("http")).map(str::to_string))
}

fn fetch_streamserver(http: &Http, user: &str) -> Result<Value, String> {
    let ss_url = url::Url::parse_with_params(
        "https://twitcasting.tv/streamserver.php",
        &[("target", user), ("mode", "client"), ("player", "pc_web")],
    )
    .map_err(|e| format!("Invalid TwitCasting user {user}: {e}"))?;
    http.get_json(ss_url.as_str(), &[("Accept", "application/json")])
        .map_err(|e| format!("TwitCasting stream info failed: {e}"))
}

fn metastream_fallback(http: &Http, ss: &Value, user: &str) -> Option<String> {
    if !ss["hls"].is_object() {
        return None;
    }
    let u = format!("https://twitcasting.tv/{user}/metastream.m3u8");
    let page = http.get(&u, &[("Origin", ORIGIN), ("Referer", REFERER)]).ok()?;
    (page.status == 200 && page.body.contains("#EXTM3U")).then_some(u)
}

fn live_media(http: &Http, user: &str, movie_id: Option<&str>, html: &str, webpage_url: &str) -> Result<Extracted, String> {
    let ss = fetch_streamserver(http, user)?;
    let ss_live = ss.pointer("/movie/live").and_then(Value::as_bool).unwrap_or(false);
    if !ss_live && !is_onlive_html(html) {
        return Err(format!("{user} is not live on TwitCasting right now"));
    }
    check_gates(html)?;
    let hls = pick_live_hls(&ss)
        .or_else(|| metastream_fallback(http, &ss, user))
        .ok_or_else(|| format!("TwitCasting gave no public HLS stream for {user} (the stream may be member-only, password-protected, or age-gated)"))?;
    let id = movie_id
        .map(str::to_string)
        .or_else(|| ss.pointer("/movie/id").and_then(Value::as_u64).map(|n| n.to_string()))
        .unwrap_or_else(|| user.to_string());
    Ok(Extracted::Media(Media {
        id: id.clone(),
        title: page_title(html, &format!("{user} live #{id}")),
        uploader: page_uploader(html, user),
        duration: None,
        extractor: NAME.into(),
        webpage_url: webpage_url.into(),
        thumbnail: meta_content(html, "og:image").map(|s| normalize_url(&s)),
        formats: vec![twitcasting_hls(&hls)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

fn live(http: &Http, user: &str) -> Result<Extracted, String> {
    let webpage_url = format!("https://twitcasting.tv/{user}");
    let page = http.get(&webpage_url, &[])?;
    if page.status == 404 {
        return Err(format!("TwitCasting user {user} was not found"));
    }
    if page.status >= 400 {
        return Err(format!("TwitCasting returned HTTP {} for {user}", page.status));
    }
    // Check password / empty-state overlays before streamserver, because a locked live channel can
    // render the lock form instead of the player.
    if PASSWORD_FORM.is_match(&page.body) || page.body.contains("tw-player-page-lock-empty-state") {
        return Err("This TwitCasting live stream is password-protected; password-protected streams are not supported".into());
    }
    live_media(http, user, None, &page.body, &webpage_url)
}

/// Minimal standard Base64 decoder for `data-movie-playlist`'s reversed-base64 encoding.
fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return None;
    }
    let val = |b: u8| -> Option<u32> {
        Some(match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        })
    };
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks_exact(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        let c = if chunk[2] == b'=' { None } else { Some(val(chunk[2])?) };
        let d = if chunk[3] == b'=' { None } else { Some(val(chunk[3])?) };
        let n = (a << 18) | (b << 12) | (c.unwrap_or(0) << 6) | d.unwrap_or(0);
        out.push((n >> 16) as u8);
        if c.is_some() {
            out.push(((n >> 8) & 0xff) as u8);
        }
        if d.is_some() {
            out.push((n & 0xff) as u8);
        }
    }
    Some(out)
}

fn parse_playlist_json(raw: &str) -> Option<Value> {
    let unescaped = unescape_html(raw);
    if let Ok(v) = serde_json::from_str::<Value>(&unescaped) {
        return Some(v);
    }
    let reversed: String = unescaped.trim().chars().rev().collect();
    let decoded = decode_base64(&reversed)?;
    serde_json::from_slice::<Value>(&decoded).ok()
}

fn playlist_items(v: &Value) -> Option<&[Value]> {
    for key in ["2", "1", "0"] {
        if let Some(arr) = v.get(key).and_then(Value::as_array) {
            return Some(arr.as_slice());
        }
    }
    v.as_object()?.values().find_map(Value::as_array).map(Vec::as_slice)
}

fn movie(http: &Http, user: &str, id: &str) -> Result<Extracted, String> {
    let webpage_url = format!("https://twitcasting.tv/{user}/movie/{id}");
    let page = http.get(&webpage_url, &[])?;
    if page.status == 404 {
        return Err(format!("TwitCasting movie {id} was not found"));
    }
    if page.status >= 400 {
        return Err(format!("TwitCasting returned HTTP {} for movie {id}", page.status));
    }
    if is_onlive_html(&page.body) {
        return live_media(http, user, Some(id), &page.body, &webpage_url);
    }
    check_gates(&page.body)?;

    let playlist_val = DATA_PLAYLIST
        .captures(&page.body)
        .and_then(|c| c.get(1).or_else(|| c.get(2)))
        .and_then(|m| parse_playlist_json(m.as_str()));
    let items = playlist_val.as_ref().and_then(playlist_items).unwrap_or(&[]);

    let hls_url = DATA_MOVIE_URL
        .captures(&page.body)
        .and_then(|c| c.get(1).or_else(|| c.get(2)))
        .map(|m| unescape_html(m.as_str()))
        .filter(|u| u.starts_with("http"))
        .or_else(|| {
            items
                .iter()
                .find_map(|it| it.pointer("/source/url").and_then(Value::as_str).filter(|u| u.starts_with("http")).map(str::to_string))
        })
        .ok_or("TwitCasting gave no playable HLS stream for this movie")?;

    let duration_ms: u64 = items.iter().filter_map(|it| it["duration"].as_u64()).sum();
    let duration = (duration_ms > 0)
        .then_some(duration_ms / 1000)
        .or_else(|| DURATION_TIME.captures(&page.body).and_then(|c| parse_duration(&clean_html(&c[1]))).map(|d| d as u64));

    let thumbnail = items
        .first()
        .and_then(|it| it["thumbnailUrl"].as_str())
        .map(str::to_string)
        .or_else(|| meta_content(&page.body, "og:image"))
        .map(|s| normalize_url(&s));

    Ok(Extracted::Media(Media {
        id: id.to_string(),
        title: page_title(&page.body, &format!("Live #{id}")),
        uploader: page_uploader(&page.body, user),
        duration,
        extractor: NAME.into(),
        webpage_url,
        thumbnail,
        formats: vec![twitcasting_hls(&hls_url)],
        subtitles: vec![],
        filename: None, live: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::{Target, check_gates, matches, parse_playlist_json, pick_live_hls, playlist_items, target};
    use serde_json::json;

    #[test]
    fn hosts() {
        assert!(matches("twitcasting.tv"));
        assert!(matches("www.twitcasting.tv"));
        assert!(matches("en.twitcasting.tv"));
        assert!(matches("ja.twitcasting.tv"));
        assert!(matches("ssl.twitcasting.tv"));
        assert!(!matches("dl193248.twitcasting.tv"));
        assert!(!matches("dvr193201.twitcasting.tv"));
        assert!(!matches("202-218-143-90.twitcasting.tv"));
        assert!(!matches("frontendapi.twitcasting.tv"));
        assert!(!matches("twitcasting.tv.example.com"));
    }

    #[test]
    fn urls() {
        assert_eq!(target("https://twitcasting.tv/sanji252525"), Some(Target::Live("sanji252525".into())));
        assert_eq!(target("https://en.twitcasting.tv/c:sudokuencyclopedia/"), Some(Target::Live("c:sudokuencyclopedia".into())));
        assert_eq!(target("https://twitcasting.tv/c%3Asudokuencyclopedia"), Some(Target::Live("c:sudokuencyclopedia".into())));
        assert_eq!(
            target("https://twitcasting.tv/nyan56see/movie/844103495"),
            Some(Target::Movie { user: "nyan56see".into(), id: "844103495".into() })
        );
        assert_eq!(
            target("https://twitcasting.tv/ivetesangalo/twplayer/2357609?foo=1"),
            Some(Target::Movie { user: "ivetesangalo".into(), id: "2357609".into() })
        );
        assert_eq!(target("https://twitcasting.tv/"), None);
        assert_eq!(target("https://twitcasting.tv/rankingindex.php"), None);
        assert_eq!(target("https://twitcasting.tv/streamserver.php?target=sanji252525"), None);
        assert_eq!(target("https://twitcasting.tv/natsuiromatsuri/show/"), None);
        assert_eq!(target("https://twitcasting.tv/nyan56see/movie/abc"), None);
    }

    #[test]
    fn live_hls_picks_plain_hls_only() {
        let ss = json!({
            "tc-hls": {"streams": {
                "low": "https://cdn.twitcasting.tv/low.m3u8",
                "medium": "https://cdn.twitcasting.tv/med.m3u8",
                "high": "https://cdn.twitcasting.tv/high.m3u8"
            }},
            "llfmp4": {"streams": {"main": "wss://cdn.twitcasting.tv/ws"}}
        });
        assert_eq!(pick_live_hls(&ss).as_deref(), Some("https://cdn.twitcasting.tv/high.m3u8"));

        let med_only = json!({
            "tc-hls": {"streams": {"medium": "https://cdn.twitcasting.tv/med.m3u8"}},
            "llfmp4": {"streams": {"main": "wss://cdn.twitcasting.tv/ws"}}
        });
        assert_eq!(pick_live_hls(&med_only).as_deref(), Some("https://cdn.twitcasting.tv/med.m3u8"));

        let ws_only = json!({
            "llfmp4": {"streams": {"main": "wss://cdn.twitcasting.tv/ws"}},
            "webrtc": {"streams": {"base": "wss://cdn.twitcasting.tv/rtc"}}
        });
        assert_eq!(pick_live_hls(&ws_only), None);
    }

    #[test]
    fn playlist_json_and_reversed_base64() {
        let raw = r#"{"2":[{"duration":1215000,"source":{"url":"https:\/\/dl193248.twitcasting.tv\/master.m3u8"}}]}"#;
        let v = parse_playlist_json(raw).unwrap();
        let items = playlist_items(&v).unwrap();
        assert_eq!(items[0]["source"]["url"].as_str(), Some("https://dl193248.twitcasting.tv/master.m3u8"));

        // Reversed base64 of `{"2":[{"source":{"url":"https://h/m.m3u8"}}]}`
        let rev_b64 = "91Vf9JCO1NTbu02Lo9yL6MHc0RHaiojIsJXdisnOiU2YyV3bzJyebpjIyIye";
        let v2 = parse_playlist_json(rev_b64).unwrap();
        assert_eq!(playlist_items(&v2).unwrap()[0]["source"]["url"].as_str(), Some("https://h/m.m3u8"));
    }

    #[test]
    fn gate_errors() {
        let pwd = r#"<form method="POST"><input type="text" name="password" value=""></form>"#;
        assert!(check_gates(pwd).unwrap_err().contains("password-protected"));

        let login = r#"<div class="tw-player-empty-message">Login required to watch</div>"#;
        assert!(check_gates(login).unwrap_err().contains("requires sign-in"));

        let group = r#"<div class="tw-player-empty-message">This broadcast is for group members only</div>"#;
        assert!(check_gates(group).unwrap_err().contains("member-only"));

        let age = r#"<div class="tw-player-empty-message">You must be 18 or older to view this content</div>"#;
        assert!(check_gates(age).unwrap_err().contains("age-gated"));

        let unpub = r#"<div class="tw-player-empty-message">This video is not published</div>"#;
        assert_eq!(check_gates(unpub).unwrap_err(), "TwitCasting says: This video is not published");

        assert!(check_gates("<html><body><div id='player'></div></body></html>").is_ok());
    }
}
