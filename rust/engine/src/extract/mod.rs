//! Extractor registry: maps a link to the site extractor that owns it.

pub mod generic;
pub mod twitter;
pub mod youtube;

use crate::http::Http;
use crate::model::{Extracted, Options};

/// Name of the extractor that will handle `url`.
pub fn site_for(url: &str) -> Option<&'static str> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    Some(if youtube::matches(&host) {
        youtube::NAME
    } else if twitter::matches(&host) {
        twitter::NAME
    } else {
        generic::NAME
    })
}

pub fn extract(http: &Http, url: &str, opts: &Options) -> Result<Extracted, String> {
    extract_depth(http, url, opts, 0)
}

fn extract_depth(http: &Http, url: &str, opts: &Options, depth: u8) -> Result<Extracted, String> {
    match site_for(url).ok_or_else(|| format!("Not a valid web link: {url}"))? {
        youtube::NAME => youtube::extract(http, url, opts),
        twitter::NAME => twitter::extract(http, url, opts),
        _ => generic::extract(http, url, opts, depth),
    }
}

/// Per-site support status shown in the app. Keep in step with docs/COMPATIBILITY.md.
pub const SITES: &[(&str, &str)] = &[
    ("YouTube / YouTube Music", "Videos, Shorts, playlists, audio-only, existing captions. No sign-in; 'made for kids' and age-restricted videos fail."),
    ("X / Twitter", "Public posts with video, GIF or photos via the public embed endpoint. No sign-in."),
    ("Direct file links", "Any HTTP(S) file is saved byte-for-byte with its server-provided name."),
    ("HLS (.m3u8)", "Unencrypted HLS streams, including separate audio renditions."),
    ("Other sites", "Generic discovery of Open Graph / <video> / JSON-LD media only. Not a match for yt-dlp's site coverage."),
];
