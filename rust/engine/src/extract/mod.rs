//! Extractor registry: maps a link to the site extractor that owns it.

pub mod archiveorg;
pub mod bandcamp;
pub mod bilibili;
pub mod niconico;
pub mod kick;
pub mod odysee;
pub mod bluesky;
pub mod dailymotion;
pub mod facebook;
pub mod generic;
pub mod imgur;
pub mod instagram;
pub mod peertube;
pub mod pinterest;
pub mod reddit;
pub mod soundcloud;
pub mod ted;
pub mod tiktok;
pub mod twitch;
pub mod twitter;
pub mod vimeo;
pub mod youtube;

use crate::http::Http;
use crate::model::{Extracted, Format, Options, Protocol};

/// Name of the extractor that will handle `url`.
pub fn site_for(url: &str) -> Option<&'static str> {
    if bluesky::post_ref(url).is_some() {
        return Some(bluesky::NAME); // also covers at:// URIs, which are not web URLs
    }
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    Some(if youtube::matches(&host) {
        youtube::NAME
    } else if twitter::matches(&host) {
        twitter::NAME
    } else if vimeo::matches(&host) {
        vimeo::NAME
    } else if dailymotion::matches(&host) {
        dailymotion::NAME
    } else if bluesky::matches(&host) {
        bluesky::NAME
    } else if archiveorg::matches(&host) {
        archiveorg::NAME
    } else if bandcamp::matches(&host) {
        bandcamp::NAME
    } else if imgur::matches(&host) {
        imgur::NAME
    } else if soundcloud::matches(&host) {
        soundcloud::NAME
    } else if odysee::matches(&host) {
        odysee::NAME
    } else if kick::matches(&host) {
        kick::NAME
    } else if niconico::matches(&host) {
        niconico::NAME
    } else if bilibili::matches(&host) {
        bilibili::NAME
    } else if ted::matches(&host) {
        ted::NAME
    } else if pinterest::matches(&host) {
        pinterest::NAME
    } else if twitch::matches(&host) {
        twitch::NAME
    } else if tiktok::matches(&host) {
        tiktok::NAME
    } else if facebook::matches(&host) {
        facebook::NAME
    } else if instagram::matches(&host) {
        instagram::NAME
    } else if reddit::matches(&host) {
        reddit::NAME
    } else if peertube::video_id(url).is_some() {
        peertube::NAME
    } else {
        generic::NAME
    })
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    // Links copied out of HTML can carry escaped ampersands ("&amp;v=..."), sometimes twice over.
    let mut url = url.trim().to_string();
    while url.contains("&amp;") {
        url = url.replace("&amp;", "&");
    }
    // yt-dlp's "peertube:host:id" shorthand.
    if let Some((host, id)) = url.strip_prefix("peertube:").and_then(|r| r.split_once(':')) {
        url = format!("https://{host}/videos/watch/{id}");
    }
    extract_depth(http, &url, opts, 0)
}

fn extract_depth(http: &Http, url: &str, opts: &Options, depth: u8) -> Result<Extracted, String> {
    match site_for(url).ok_or_else(|| format!("Not a valid web link: {url}"))? {
        youtube::NAME => youtube::extract(http, url, opts),
        twitter::NAME => twitter::extract(http, url, opts),
        vimeo::NAME => vimeo::extract(http, url, opts),
        dailymotion::NAME => dailymotion::extract(http, url, opts),
        bluesky::NAME => bluesky::extract(http, url, opts),
        archiveorg::NAME => archiveorg::extract(http, url, opts),
        bandcamp::NAME => bandcamp::extract(http, url, opts),
        imgur::NAME => imgur::extract(http, url, opts),
        soundcloud::NAME => soundcloud::extract(http, url, opts),
        peertube::NAME => peertube::extract(http, url, opts),
        reddit::NAME => reddit::extract(http, url, opts),
        instagram::NAME => instagram::extract(http, url, opts),
        facebook::NAME => facebook::extract(http, url, opts),
        tiktok::NAME => tiktok::extract(http, url, opts),
        twitch::NAME => twitch::extract(http, url, opts),
        pinterest::NAME => pinterest::extract(http, url, opts),
        ted::NAME => ted::extract(http, url, opts),
        bilibili::NAME => bilibili::extract(http, url, opts),
        niconico::NAME => niconico::extract(http, url, opts),
        kick::NAME => kick::extract(http, url, opts),
        odysee::NAME => odysee::extract(http, url, opts),
        _ => generic::extract(http, url, opts, depth),
    }
}

/// An HLS master playlist; the downloader picks the variant (and separate audio) at download time.
pub(crate) fn hls_format(url: &str) -> Format {
    Format {
        id: "hls".into(),
        url: url.into(),
        protocol: Protocol::Hls,
        ext: "mp4".into(),
        vcodec: Some("avc1".into()),
        acodec: Some("mp4a".into()),
        height: None,
        fps: None,
        bitrate: None,
        filesize: None,
        language: None,
        preferred: true,
        headers: vec![],
    }
}

/// A progressive file. Codecs follow the extension: audio extensions get audio only, images
/// neither (kept as plain files), the rest video and audio with codecs "unknown".
pub(crate) fn file_format(id: &str, url: &str, ext: &str) -> Format {
    let audio_only = matches!(ext, "mp3" | "m4a" | "ogg" | "oga" | "opus" | "flac" | "wav" | "aac" | "weba" | "wma");
    let image = matches!(ext, "jpg" | "jpeg" | "png" | "gif" | "webp" | "avif");
    Format {
        id: id.into(),
        url: url.into(),
        protocol: Protocol::Https,
        ext: ext.into(),
        vcodec: (!audio_only && !image).then(|| "unknown".into()),
        acodec: (!image).then(|| if audio_only { ext.into() } else { "unknown".into() }),
        height: None,
        fps: None,
        bitrate: None,
        filesize: None,
        language: None,
        preferred: true,
        headers: vec![],
    }
}

/// A path segment percent-encoded (RFC 3986 unreserved characters kept), for file names in URLs.
pub(crate) fn encode_path(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Per-site support status shown in the app. Keep in step with docs/COMPATIBILITY.md.
pub const SITES: &[(&str, &str)] = &[
    ("YouTube / YouTube Music", "Videos, Shorts, playlists, audio-only, existing captions. No sign-in; 'made for kids' and age-restricted videos fail."),
    ("X / Twitter", "Public posts with video, GIF or photos via the public embed endpoint. No sign-in."),
    ("Vimeo", "Mostly blocked: Vimeo now streams logged-out plays with DRM (FairPlay/Widevine/PlayReady); those fail with a plain DRM error. Only DRM-free videos download."),
    ("Dailymotion", "Videos via the player metadata API (HLS)."),
    ("Instagram", "Public posts and reels (video, photos, carousels) without sign-in; Instagram rate-limits logged-out viewers, which shows as a login redirect."),
    ("Facebook", "Public videos and reels (HD/SD and DASH) without sign-in. Login-walled videos fail."),
    ("Reddit", "Video posts (v.redd.it HLS) through the embed page; works where Reddit's JSON API is blocked."),
    ("TikTok", "Videos via the page's rehydration data. Unverified: tiktok.com was unreachable from the test network on 2026-12-15."),
    ("Twitch", "Clips and past broadcasts (VODs). Live channels and subscriber-only VODs fail."),
    ("Kick", "Clips and past broadcasts. Live channels and subscriber-only videos fail."),
    ("Pinterest", "Video, story and image pins; embedded videos are handed to their own site."),
    ("TED", "Talks (HLS and progressive H.264); YouTube-hosted talks go through YouTube."),
    ("Bilibili", "Videos (BV/av ids) up to 1080p without sign-in, multi-part videos as playlists. Paid and member-only videos fail."),
    ("Niconico", "Guest-viewable videos (encrypted HLS, decrypted with the stream's own key). Japan-only, member and paid videos fail."),
    ("Odysee / LBRY", "Videos and audio (original upload). Channels and livestreams are not supported."),
    ("Bluesky", "Public posts with video (own, next to a quote, or in the quoted post) via the public API: original upload, HLS fallback, captions."),
    ("Internet Archive", "Items at archive.org/details/...: single videos and recordings, and multi-file items as playlists. Restricted items fail."),
    ("Bandcamp", "Tracks and albums on *.bandcamp.com: the free 128 kbps MP3 stream only. Purchase-only tracks fail."),
    ("Imgur", "Posts, albums and galleries; animated images as MP4."),
    ("SoundCloud", "Tracks, sets and artist pages: the public stream (MP3 or AAC). Go+-only tracks (30 s previews) and DRM streams fail."),
    ("PeerTube", "Videos on any PeerTube instance (/videos/watch/..., /w/...), with captions."),
    ("Direct file links", "Any HTTP(S) file is saved byte-for-byte with its server-provided name."),
    ("HLS (.m3u8)", "HLS streams, unencrypted or AES-128, including separate audio renditions. SAMPLE-AES and DRM streams fail."),
    ("Other sites", "Generic discovery of Open Graph / <video> / JSON-LD media only. Not a match for yt-dlp's site coverage."),
];
