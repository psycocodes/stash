//! YouTube and YouTube Music: single videos, Shorts, playlists and existing caption tracks.
//!
//! Independent implementation. yt-dlp's `extractor/youtube` (Unlicense) was read as a reference
//! for InnerTube client parameters only. Verified live on 2026-12-15: the JS-less `VISIONOS`
//! client returns direct, unthrottled stream URLs when given watch-page visitor data, and for a
//! live stream an HLS playlist whose segments download without a PO token.
//! Limits: no JS challenge solver, so clients that need one are not used; "made for kids"
//! videos are not served to `VISIONOS`; age-restricted and members-only videos need sign-in,
//! which v1 does not offer.

use crate::errors::{BOT_CHECK, ErrorCode};
use crate::http::{BROWSER_UA, Http};
use crate::model::{Extracted, Format, Media, Options, Playlist, PlaylistEntry, Protocol, Subtitle, first_thumbnail};
use regex::Regex;
use serde_json::{Value, json};
use ytdlp_utils::parse_duration;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

pub const NAME: &str = "youtube";

/// Whether `url` leads here, without parsing all of it: asked for every waiting job.
pub fn is_link(url: &str) -> bool {
    matches(&crate::http::host_of(url))
}

pub fn matches(host: &str) -> bool {
    let h = host.trim_start_matches("www.").trim_start_matches("m.").trim_start_matches("music.");
    h == "youtube.com" || h == "youtu.be" || h == "youtube-nocookie.com" || h == "youtubekids.com"
}

struct Client {
    name: &'static str,
    number: &'static str,
    version: &'static str,
    ua: &'static str,
    extra: fn() -> Value,
}

/// Clients tried in order. Values are volatile; see docs/COMPATIBILITY.md.
const CLIENTS: &[Client] = &[
    Client {
        name: "VISIONOS",
        number: "101",
        version: "1.02",
        ua: "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15",
        extra: || json!({"deviceMake": "Apple", "deviceModel": "RealityDevice17,1", "osName": "visionOS", "osVersion": "26.5.23O471"}),
    },
    Client {
        name: "IOS_PRODUCER",
        number: "92",
        version: "0.147.945",
        ua: "com.google.ios.youtubeproducer/0.147.945 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)",
        extra: || json!({"deviceMake": "Apple", "deviceModel": "iPhone16,2", "osName": "iPhone", "osVersion": "18.3.2.22D82"}),
    },
    // Last: YouTube refuses its media addresses now and then, and it has no live HLS playlist.
    Client {
        name: "ANDROID_VR",
        number: "28",
        version: "1.65.10",
        ua: "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
        extra: || json!({"deviceMake": "Oculus", "deviceModel": "Quest 3", "androidSdkVersion": 32, "osName": "Android", "osVersion": "12L"}),
    },
];

#[cfg(not(test))]
fn origin() -> String {
    "https://www.youtube.com".into()
}
#[cfg(test)]
use tests::origin;

const WEB_VERSION: &str = "2.20260708.00.00";

fn id_chars(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub fn video_id(u: &url::Url) -> Option<String> {
    let host = u.host_str().unwrap_or("");
    let cand = if host.ends_with("youtu.be") {
        u.path_segments().and_then(|mut s| s.next()).map(str::to_string)
    } else if let Some(v) = u.query_pairs().find(|(k, _)| k == "v") {
        Some(v.1.to_string())
    } else {
        let segs: Vec<&str> = u.path_segments().map(|s| s.collect()).unwrap_or_default();
        match segs.as_slice() {
            ["shorts" | "live" | "embed" | "v" | "e", id, ..] => Some(id.to_string()),
            _ => None,
        }
    };
    // "videoseries" (an embedded playlist) happens to be 11 characters long.
    cand.filter(|c| c.len() == 11 && id_chars(c) && c != "videoseries")
}

pub fn playlist_id(u: &url::Url) -> Option<String> {
    u.query_pairs()
        .find(|(k, _)| k == "list")
        .map(|(_, v)| v.to_string())
        .filter(|v| v.len() >= 10 && id_chars(v))
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    let u = url::Url::parse(url).map_err(|e| e.to_string())?;
    let vid = video_id(&u);
    let list = playlist_id(&u);
    let want_list = match (opts.playlist, &vid) {
        (Some(p), Some(_)) => p,
        (_, None) => true,
        (None, Some(_)) => false,
    };
    match (want_list, list, vid) {
        (true, Some(list), _) => playlist(http, &list),
        (_, _, Some(vid)) => video(http, &vid).map(Extracted::Media),
        _ => Err("Unsupported YouTube link: no video or playlist ID found (channels are not supported yet)".into()),
    }
}

/// Watch-page visitor data is not tied to one video: reusing it saves the ~150 kB page (about a
/// second) on every later video of a playlist or batch.
static VISITOR: Mutex<Option<(Instant, String)>> = Mutex::new(None);
const VISITOR_TTL: Duration = Duration::from_secs(30 * 60);

static VISITOR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""VISITOR_DATA":"([^"]+)""#).unwrap());
static INITIAL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"ytInitialPlayerResponse\s*=\s*(\{.+?\})\s*;\s*(?:var\s|</script>)").unwrap());

fn cached_visitor() -> Option<String> {
    let mem = VISITOR.lock().unwrap().as_ref().filter(|(t, _)| t.elapsed() < VISITOR_TTL).map(|(_, v)| v.clone());
    // A previous run's visitor data saves the watch page; a rejected one is replaced (see `video`).
    mem.or_else(|| crate::persist::get("youtube.visitor", VISITOR_TTL).filter(|v| !v.is_empty()))
}

/// The next video asks for new visitor data: YouTube ties refusals to it as well as to the address.
pub(crate) fn forget_visitor() {
    *VISITOR.lock().unwrap() = None;
    crate::persist::put("youtube.visitor", "");
}

fn visitor_data(http: &Http, vid: &str) -> Result<(String, Value), String> {
    let page = http.get(
        &format!("{}/watch?v={vid}&hl=en&bpctr=9999999999&has_verified=1", origin()),
        &[("Cookie", "SOCS=CAI; PREF=hl=en"), ("Accept-Language", "en"), ("User-Agent", BROWSER_UA)],
    )?;
    let vd = VISITOR_RE
        .captures(&page.body)
        .map(|c| c[1].to_string())
        .ok_or("YouTube watch page did not include visitor data (consent or bot check page?)")?;
    let initial = INITIAL_RE.captures(&page.body).and_then(|c| serde_json::from_str(&c[1]).ok()).unwrap_or(Value::Null);
    *VISITOR.lock().unwrap() = Some((Instant::now(), vd.clone()));
    crate::persist::put("youtube.visitor", &vd);
    Ok((vd, initial))
}

fn player(http: &Http, c: &Client, vid: &str, vd: &str) -> Result<Value, String> {
    let mut client = (c.extra)();
    let m = client.as_object_mut().unwrap();
    m.insert("clientName".into(), c.name.into());
    m.insert("clientVersion".into(), c.version.into());
    m.insert("userAgent".into(), c.ua.into());
    m.insert("hl".into(), "en".into());
    m.insert("visitorData".into(), vd.into());
    let body = json!({"context": {"client": client}, "videoId": vid, "contentCheckOk": true, "racyCheckOk": true});
    http.post_json(
        &format!("{}/youtubei/v1/player?prettyPrint=false", origin()),
        &[
            ("User-Agent", c.ua),
            ("X-YouTube-Client-Name", c.number),
            ("X-YouTube-Client-Version", c.version),
            ("X-Goog-Visitor-Id", vd),
            ("Origin", "https://www.youtube.com"),
        ],
        &body,
    )
}

/// YouTube asks this address or this visitor to prove it is a person; the video itself is fine.
fn bot_check(e: &str) -> bool {
    ErrorCode::of(e) == ErrorCode::BotCheck
}

fn video(http: &Http, vid: &str) -> Result<Media, String> {
    // A cached visitor ID skips the watch page; if YouTube rejects it, fetch a fresh one once.
    let cached = cached_visitor();
    let fresh = cached.is_none();
    let first = match cached {
        Some(vd) => video_with(http, vid, &vd, None, false),
        None => fresh_video(http, vid, false),
    };
    let e = match first {
        Err(e) if !fresh || bot_check(&e) => e,
        r => return r,
    };
    let again = if bot_check(&e) {
        // A new visitor from the other kind of address, as every client: the most that can differ.
        match fresh_video(&http.ipv4(), vid, true) {
            Err(e) if e.starts_with("request to ") => fresh_video(http, vid, true), // no IPv4 here
            r => r,
        }
    } else {
        fresh_video(http, vid, true)
    };
    again.map_err(|e2| {
        if bot_check(&e2) {
            forget_visitor();
        }
        if e2.starts_with("YouTube says: ") { e2 } else { e }
    })
}

fn fresh_video(http: &Http, vid: &str, insist: bool) -> Result<Media, String> {
    let (vd, initial) = visitor_data(http, vid)?;
    video_with(http, vid, &vd, Some(initial), insist)
}

/// `initial` is the watch page's player response when it was fetched; it is fetched only if the
/// API answer lacks details or captions. Unless told to `insist`, a bot check ends it: the other
/// clients would only add requests from a visitor YouTube already doubts.
fn video_with(http: &Http, vid: &str, vd: &str, mut initial: Option<Value>, insist: bool) -> Result<Media, String> {
    let mut last_reason = String::from("no client returned streams");
    for c in CLIENTS {
        let pr = match player(http, c, vid, vd) {
            Ok(v) => v,
            Err(e) => {
                last_reason = e;
                continue;
            }
        };
        let status = pr.pointer("/playabilityStatus/status").and_then(Value::as_str).unwrap_or("");
        if status != "OK" {
            let reason = pr.pointer("/playabilityStatus/reason").and_then(Value::as_str).unwrap_or(status);
            last_reason = format!("YouTube says: {reason}");
            if bot_check(&last_reason) {
                last_reason = BOT_CHECK.into();
                if !insist {
                    break;
                }
            }
            continue;
        }
        // A live stream is recorded from its HLS playlist (muxed TS); its adaptive formats are segmented.
        let live = live_now(&pr);
        let formats = match pr.pointer("/streamingData/hlsManifestUrl").and_then(Value::as_str) {
            Some(h) if live => {
                let mut f = super::hls_format(h);
                f.headers = vec![("User-Agent".into(), c.ua.into())];
                vec![f]
            }
            _ => parse_formats(&pr, c.ua),
        };
        if formats.is_empty() {
            last_reason = format!("{} client returned no direct stream URLs", c.name);
            continue;
        }
        let mut subtitles = parse_captions(&pr);
        if (subtitles.is_empty() || pr.get("videoDetails").is_none()) && initial.is_none() {
            initial = visitor_data(http, vid).ok().map(|(_, i)| i);
        }
        let initial = initial.as_ref().unwrap_or(&Value::Null);
        let details = pr.get("videoDetails").unwrap_or(&initial["videoDetails"]);
        if subtitles.is_empty() {
            subtitles = parse_captions(initial);
        }
        return Ok(Media {
            id: vid.to_string(),
            title: details["title"].as_str().unwrap_or(vid).to_string(),
            uploader: details["author"].as_str().map(str::to_string),
            duration: details["lengthSeconds"].as_str().and_then(|s| s.parse().ok()).filter(|_| !live),
            extractor: NAME.into(),
            webpage_url: format!("https://www.youtube.com/watch?v={vid}"),
            thumbnail: Some(format!("https://i.ytimg.com/vi/{vid}/hqdefault.jpg")),
            formats,
            subtitles,
            filename: None, live,
        });
    }
    Err(last_reason)
}

/// On air now. Ended streams and DVR replays report `isLive` false; upcoming ones fail playability first.
fn live_now(pr: &Value) -> bool {
    let d = &pr["videoDetails"];
    d["isLive"].as_bool() == Some(true) && d["isUpcoming"].as_bool() != Some(true)
}

fn parse_codecs(mime: &str) -> (String, String, Vec<String>) {
    // video/mp4; codecs="avc1.64002A, mp4a.40.2"
    let (kind, rest) = mime.split_once('/').unwrap_or((mime, ""));
    let container = rest.split(';').next().unwrap_or("").trim().to_string();
    let codecs = mime
        .split("codecs=")
        .nth(1)
        .map(|c| c.trim_matches('"').split(',').map(|s| s.trim().to_string()).collect())
        .unwrap_or_default();
    (kind.to_string(), container, codecs)
}

fn parse_formats(pr: &Value, ua: &str) -> Vec<Format> {
    let mut out = Vec::new();
    let sd = &pr["streamingData"];
    let all = sd["formats"].as_array().into_iter().flatten().chain(sd["adaptiveFormats"].as_array().into_iter().flatten());
    for f in all {
        let Some(url) = f["url"].as_str() else { continue }; // ciphered: needs a JS solver
        if f.get("drmFamilies").is_some() {
            continue; // never touch DRM-protected streams
        }
        let mime = f["mimeType"].as_str().unwrap_or("");
        let (kind, container, codecs) = parse_codecs(mime);
        let (mut vcodec, mut acodec) = (None, None);
        for c in &codecs {
            if c.starts_with("mp4a") || c.starts_with("opus") || c.starts_with("vorbis") || c.starts_with("ec-3") || c.starts_with("ac-3") {
                acodec = Some(c.clone());
            } else {
                vcodec = Some(c.clone());
            }
        }
        if kind == "audio" {
            vcodec = None;
        }
        let ext = match (kind.as_str(), container.as_str()) {
            ("audio", "mp4") => "m4a",
            (_, "webm") => "webm",
            (_, "3gpp") => "3gp",
            _ => "mp4",
        };
        let track = &f["audioTrack"];
        let is_default_track = track["audioIsDefault"].as_bool().unwrap_or(true);
        let drc = f["isDrc"].as_bool().unwrap_or(false);
        let itag = f["itag"].as_u64().unwrap_or(0);
        out.push(Format {
            id: format!("{itag}{}{}", if drc { "-drc" } else { "" }, track["id"].as_str().map(|t| format!("-{t}")).unwrap_or_default()),
            url: url.to_string(),
            protocol: Protocol::Https,
            ext: ext.into(),
            vcodec,
            acodec,
            height: f["height"].as_u64().map(|h| h as u32).filter(|_| kind == "video"),
            fps: f["fps"].as_u64().map(|v| v as u32),
            bitrate: f["bitrate"].as_u64().or(f["averageBitrate"].as_u64()),
            filesize: f["contentLength"].as_str().and_then(|s| s.parse().ok()),
            language: track["id"].as_str().map(|s| s.split('.').next().unwrap_or(s).to_string()),
            preferred: is_default_track && !drc,
            animated_gif: false,
            headers: vec![("User-Agent".into(), ua.into())],
        });
    }
    out
}

fn text_of(v: &Value) -> Option<String> {
    v["simpleText"].as_str().map(str::to_string).or_else(|| {
        v["runs"].as_array().map(|r| r.iter().filter_map(|x| x["text"].as_str()).collect::<String>())
    })
}

fn parse_captions(pr: &Value) -> Vec<Subtitle> {
    let tracks = pr.pointer("/captions/playerCaptionsTracklistRenderer/captionTracks").and_then(Value::as_array);
    let mut out = Vec::new();
    for t in tracks.into_iter().flatten() {
        let Some(base) = t["baseUrl"].as_str() else { continue };
        let Ok(mut u) = url::Url::parse(base).or_else(|_| url::Url::parse(&format!("https://www.youtube.com{base}"))) else { continue };
        let pairs: Vec<(String, String)> = u.query_pairs().filter(|(k, _)| k != "fmt").map(|(k, v)| (k.into(), v.into())).collect();
        u.query_pairs_mut().clear().extend_pairs(pairs).append_pair("fmt", "vtt");
        let lang = t["languageCode"].as_str().unwrap_or("und").to_string();
        out.push(Subtitle {
            name: text_of(&t["name"]).unwrap_or_else(|| lang.clone()),
            lang,
            url: u.to_string(),
            ext: "vtt".into(),
            auto: t["kind"].as_str() == Some("asr"),
        });
    }
    out
}

fn browse(http: &Http, body: Value) -> Result<Value, String> {
    let mut body = body;
    body["context"] = json!({"client": {"clientName": "WEB", "clientVersion": WEB_VERSION, "hl": "en"}});
    http.post_json(
        "https://www.youtube.com/youtubei/v1/browse?prettyPrint=false",
        &[("X-YouTube-Client-Name", "1"), ("X-YouTube-Client-Version", WEB_VERSION), ("Origin", "https://www.youtube.com")],
        &body,
    )
}

/// Playlist entry for a video id; the thumbnail URL needs no extra request.
fn entry(id: &str, title: Option<String>, duration: Option<u64>) -> PlaylistEntry {
    PlaylistEntry { kind: None,
        url: format!("https://www.youtube.com/watch?v={id}"),
        title,
        thumbnail: Some(format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg")),
        duration,
    }
}

/// Length from the first thumbnail badge whose text parses ("13:54"); "LIVE" or "SHORTS" badges give None.
fn badge_duration(v: &Value) -> Option<u64> {
    match v {
        Value::Object(m) => m
            .get("thumbnailBadgeViewModel")
            .and_then(|b| b["text"].as_str())
            .and_then(parse_duration)
            .map(|s| s as u64)
            .or_else(|| m.values().find_map(badge_duration)),
        Value::Array(a) => a.iter().find_map(badge_duration),
        _ => None,
    }
}

/// Collect playlist entries and continuation tokens from any browse response shape.
fn walk(v: &Value, items: &mut Vec<PlaylistEntry>, tokens: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            if let Some(l) = m.get("lockupViewModel") {
                if l["contentType"].as_str() == Some("LOCKUP_CONTENT_TYPE_VIDEO") {
                    if let Some(id) = l["contentId"].as_str() {
                        let title = l.pointer("/metadata/lockupMetadataViewModel/title/content").and_then(Value::as_str);
                        let duration = badge_duration(&l["contentImage"]);
                        items.push(entry(id, title.map(str::to_string), duration));
                    }
                }
            }
            if let Some(s) = m.get("shortsLockupViewModel") {
                if let Some(id) = s.pointer("/onTap/innertubeCommand/reelWatchEndpoint/videoId").and_then(Value::as_str) {
                    let title = s.pointer("/overlayMetadata/primaryText/content").and_then(Value::as_str);
                    items.push(entry(id, title.map(str::to_string), None));
                }
            }
            if let Some(r) = m.get("playlistVideoRenderer") {
                if let Some(id) = r["videoId"].as_str() {
                    // lengthSeconds is a string in the browse JSON; lengthText ("3:33") is the fallback.
                    let duration = r["lengthSeconds"]
                        .as_str()
                        .and_then(|s| s.parse().ok())
                        .or_else(|| r["lengthSeconds"].as_u64())
                        .or_else(|| text_of(&r["lengthText"]).and_then(|t| parse_duration(&t)).map(|s| s as u64));
                    items.push(entry(id, text_of(&r["title"]), duration));
                }
            }
            if let Some(t) = m.get("continuationCommand").and_then(|c| c["token"].as_str()) {
                tokens.push(t.to_string());
            }
            for (k, x) in m {
                if k != "lockupViewModel" && k != "playlistVideoRenderer" && k != "shortsLockupViewModel" {
                    walk(x, items, tokens);
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| walk(x, items, tokens)),
        _ => {}
    }
}

fn playlist(http: &Http, list: &str) -> Result<Extracted, String> {
    let first = browse(http, json!({"browseId": format!("VL{list}")}))?;
    let title = first
        .pointer("/metadata/playlistMetadataRenderer/title")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("Playlist {list}"));
    // e.g. "4 unavailable videos are hidden", shown when nothing playable is left.
    let alert = first.pointer("/alerts/0/alertWithButtonRenderer/text").and_then(text_of);
    let mut entries: Vec<PlaylistEntry> = Vec::new();
    let mut seen_tokens: Vec<String> = Vec::new();
    let mut page = first;
    for _ in 0..200 {
        let (mut items, mut tokens) = (Vec::new(), Vec::new());
        walk(&page, &mut items, &mut tokens);
        let before = entries.len();
        for e in items {
            if !entries.iter().any(|x| x.url == e.url) {
                entries.push(e);
            }
        }
        let next = tokens.into_iter().find(|t| !seen_tokens.contains(t));
        match next {
            Some(t) if entries.len() > before => {
                seen_tokens.push(t.clone());
                page = browse(http, json!({"continuation": t}))?;
            }
            _ => break,
        }
    }
    if entries.is_empty() {
        return Err(if title.starts_with("Playlist ") {
            "YouTube playlist is private or unavailable".into()
        } else {
            format!("The YouTube playlist \"{title}\" has no available videos{}", alert.map(|a| format!(" ({a})")).unwrap_or_default())
        });
    }
    let thumbnail = first_thumbnail(&entries);
    Ok(Extracted::Playlist(Playlist { id: list.into(), title, extractor: NAME.into(), entries, thumbnail }))
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! { static ORIGIN: std::cell::RefCell<String> = std::cell::RefCell::default(); }
    pub(super) fn origin() -> String {
        ORIGIN.with_borrow(|o| if o.is_empty() { "https://www.youtube.com".into() } else { o.clone() })
    }

    /// A YouTube that asks the first `doubted` visitors for a bot check. Returns what each request was.
    fn fake(doubted: usize) -> std::sync::Arc<Mutex<Vec<String>>> {
        use std::io::{BufRead, BufReader, Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        ORIGIN.set(format!("http://{}", server.local_addr().unwrap()));
        let log = std::sync::Arc::new(Mutex::new(Vec::new()));
        let seen = log.clone();
        std::thread::spawn(move || {
            let mut visitors = 0;
            for sock in server.incoming() {
                let mut sock = BufReader::new(sock.unwrap());
                let (mut len, mut first, mut line) = (0, String::new(), String::new());
                while sock.read_line(&mut line).unwrap() > 2 {
                    if first.is_empty() {
                        first = line.clone();
                    }
                    if let Some(n) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        len = n.trim().parse().unwrap();
                    }
                    line.clear();
                }
                let mut body = vec![0; len];
                sock.read_exact(&mut body).unwrap();
                let answer = if first.starts_with("GET /watch") {
                    visitors += 1;
                    seen.lock().unwrap().push("page".into());
                    format!(r#"{{"VISITOR_DATA":"v{visitors}"}}"#)
                } else {
                    let c = serde_json::from_slice::<Value>(&body).unwrap()["context"]["client"].take();
                    seen.lock().unwrap().push(format!("{} {}", c["visitorData"].as_str().unwrap(), c["clientName"].as_str().unwrap()));
                    let n: usize = c["visitorData"].as_str().unwrap()[1..].parse().unwrap();
                    if n <= doubted {
                        json!({"playabilityStatus": {"status": "LOGIN_REQUIRED", "reason": "Sign in to confirm you’re not a bot"}})
                    } else {
                        json!({"playabilityStatus": {"status": "OK"}, "videoDetails": {"title": "T"},
                               "streamingData": {"formats": [{"itag": 18, "url": "https://x/v", "mimeType": "video/mp4; codecs=\"avc1.42001E, mp4a.40.2\""}]}})
                    }
                    .to_string()
                };
                write!(sock.get_mut(), "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len()).unwrap();
            }
        });
        log
    }

    // One test, not three: the visitor is remembered for the whole process.
    #[test]
    fn a_bot_check_gets_one_new_visitor_and_then_every_client() {
        let http = Http::new();
        forget_visitor();
        let log = fake(1);
        assert_eq!(video(&http, "aaaaaaaaaaa").unwrap().title, "T");
        assert_eq!(*log.lock().unwrap(), ["page", "v1 VISIONOS", "page", "v2 VISIONOS"]);

        // The visitor that passed is used again.
        log.lock().unwrap().clear();
        video(&http, "bbbbbbbbbbb").unwrap();
        assert_eq!(log.lock().unwrap()[0], "v2 VISIONOS");

        forget_visitor();
        let log = fake(9);
        assert_eq!(video(&http, "aaaaaaaaaaa").unwrap_err(), BOT_CHECK);
        assert_eq!(*log.lock().unwrap(), ["page", "v1 VISIONOS", "page", "v2 VISIONOS", "v2 IOS_PRODUCER", "v2 ANDROID_VR"]);
        assert_eq!(cached_visitor(), None, "a refused visitor is not kept for the next try");
    }

    fn u(s: &str) -> url::Url {
        url::Url::parse(s).unwrap()
    }

    #[test]
    fn ids() {
        assert_eq!(video_id(&u("https://youtu.be/jNQXAC9IVRw?si=abc")).as_deref(), Some("jNQXAC9IVRw"));
        assert_eq!(video_id(&u("https://www.youtube.com/shorts/jNQXAC9IVRw")).as_deref(), Some("jNQXAC9IVRw"));
        assert_eq!(video_id(&u("https://music.youtube.com/watch?v=jNQXAC9IVRw&list=PLx")).as_deref(), Some("jNQXAC9IVRw"));
        assert_eq!(video_id(&u("https://www.youtube.com/playlist?list=PLzCxunOM5WFI6sgbAppnSgLQxxNg_d10L")), None);
        assert_eq!(video_id(&u("https://www.youtube.com/embed/videoseries?list=PL6IaIsEjSbf96XFRuNccS_RuEXwNdsoEu")), None);
        assert_eq!(
            playlist_id(&u("https://www.youtube.com/playlist?list=PLzCxunOM5WFI6sgbAppnSgLQxxNg_d10L")).as_deref(),
            Some("PLzCxunOM5WFI6sgbAppnSgLQxxNg_d10L")
        );
    }

    #[test]
    fn playlist_entries_have_thumbnails_and_durations() {
        let page = json!({"contents": [
            {"playlistVideoRenderer": {"videoId": "aaaaaaaaaaa", "title": {"runs": [{"text": "First"}]}, "lengthSeconds": "213"}},
            {"playlistVideoRenderer": {"videoId": "bbbbbbbbbbb", "title": {"simpleText": "Second"}, "lengthText": {"simpleText": "1:02"}}},
        ]});
        let (mut items, mut tokens) = (Vec::new(), Vec::new());
        walk(&page, &mut items, &mut tokens);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].url, "https://www.youtube.com/watch?v=aaaaaaaaaaa");
        assert_eq!(items[0].thumbnail.as_deref(), Some("https://i.ytimg.com/vi/aaaaaaaaaaa/hqdefault.jpg"));
        assert_eq!((items[0].title.as_deref(), items[0].duration), (Some("First"), Some(213)));
        // No lengthSeconds: falls back to the lengthText "1:02".
        assert_eq!((items[1].title.as_deref(), items[1].duration), (Some("Second"), Some(62)));
        assert_eq!(first_thumbnail(&items).as_deref(), Some("https://i.ytimg.com/vi/aaaaaaaaaaa/hqdefault.jpg"));
    }

    #[test]
    fn lockup_duration_comes_from_thumbnail_badge() {
        // Trimmed from a live browse response: the length is a bottom-overlay badge text.
        let page = json!({"contents": [
            {"lockupViewModel": {
                "contentId": "17WoOqgXsRM", "contentType": "LOCKUP_CONTENT_TYPE_VIDEO",
                "metadata": {"lockupMetadataViewModel": {"title": {"content": "With length"}}},
                "contentImage": {"thumbnailViewModel": {"overlays": [
                    {"thumbnailBottomOverlayViewModel": {"badges": [{"thumbnailBadgeViewModel": {"text": "LIVE"}}]}},
                    {"thumbnailBottomOverlayViewModel": {"badges": [{"thumbnailBadgeViewModel": {"text": "13:54"}}]}},
                ]}}
            }},
            {"lockupViewModel": {
                "contentId": "bbbbbbbbbbb", "contentType": "LOCKUP_CONTENT_TYPE_VIDEO",
                "metadata": {"lockupMetadataViewModel": {"title": {"content": "Live only"}}},
                "contentImage": {"thumbnailViewModel": {"overlays": [
                    {"thumbnailBottomOverlayViewModel": {"badges": [{"thumbnailBadgeViewModel": {"text": "LIVE"}}]}},
                ]}}
            }},
        ]});
        let (mut items, mut tokens) = (Vec::new(), Vec::new());
        walk(&page, &mut items, &mut tokens);
        assert_eq!(items.len(), 2);
        assert_eq!((items[0].title.as_deref(), items[0].duration), (Some("With length"), Some(834)));
        assert_eq!((items[1].title.as_deref(), items[1].duration), (Some("Live only"), None));
    }

    #[test]
    fn live_now_is_only_a_broadcast_on_air() {
        let live = json!({"videoDetails": {"isLive": true, "isLiveContent": true, "lengthSeconds": "0"}});
        let ended = json!({"videoDetails": {"isLive": false, "isLiveContent": true, "lengthSeconds": "3600"}});
        let vod = json!({"videoDetails": {"lengthSeconds": "600"}});
        let upcoming = json!({"videoDetails": {"isUpcoming": true, "isLive": true, "isLiveContent": true}});
        assert!(live_now(&live));
        assert!(!live_now(&ended) && !live_now(&vod) && !live_now(&upcoming));
    }

    #[test]
    fn codecs() {
        let (k, c, cs) = parse_codecs("video/mp4; codecs=\"avc1.42001E, mp4a.40.2\"");
        assert_eq!((k.as_str(), c.as_str()), ("video", "mp4"));
        assert_eq!(cs, vec!["avc1.42001E", "mp4a.40.2"]);
    }
}
